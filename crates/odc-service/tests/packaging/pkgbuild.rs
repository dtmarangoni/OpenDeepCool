use super::*;

/// `package()` installs exactly `FILES.md`'s first table, each file with its mode, from its
/// source; and nothing that enables a unit.
#[test]
fn package_installs_exactly_files_md() {
    let want: BTreeSet<(String, String, String)> = installed()
        .into_iter()
        .filter(|(_, kind, _, _)| kind != "folder")
        .map(|(path, _, mode, from)| (path, mode, from))
        .collect();
    let got = package_installs();
    assert_eq!(got, want);
    for (to, _, _) in &got {
        assert!(
            !to.contains(".wants/") && !to.contains(".requires/") && !to.starts_with("/etc/"),
            "{to}: the package enables nothing and ships nothing in /etc"
        );
    }
}

/// `build()` builds exactly the crates whose programs `package()` installs, so no test crate is
/// built on a user's PC; the functions follow Arch's Rust package guidelines, without
/// `--all-features`, which would start the app's weston tests.
#[test]
fn build_names_exactly_the_crates_whose_programs_ship() {
    let text = arch("PKGBUILD");
    let programs: BTreeSet<String> = installed()
        .into_iter()
        .filter(|(_, kind, _, _)| kind == "program")
        .map(|(path, _, _, _)| path.rsplit('/').next().expect("a name").to_owned())
        .collect();
    let build = commands(&function(&text, "build"));
    let cargo = build
        .iter()
        .find(|command| command.starts_with("cargo build "))
        .expect("build()'s cargo build");
    assert!(
        cargo.starts_with("cargo build --frozen --release -p "),
        "{cargo}"
    );
    let words: Vec<&str> = cargo.split_whitespace().collect();
    let built: BTreeSet<String> = words
        .windows(2)
        .filter(|pair| pair[0] == "-p")
        .map(|pair| pair[1].to_owned())
        .collect();
    assert_eq!(built.len(), words.iter().filter(|w| **w == "-p").count());
    assert_eq!(built, crates_of(&programs));
    assert_eq!(built.len(), 5, "{built:?}");

    let prepare = commands(&function(&text, "prepare"));
    assert!(prepare.contains(&"cargo fetch --locked --target host-tuple".to_owned()));
    let check = commands(&function(&text, "check"));
    assert!(
        check.contains(
            &"cargo test --frozen --workspace --exclude odc-e2e --exclude odc-ui-e2e --exclude \
          odc-pkg-test"
                .to_owned()
        )
    );
    for (name, body) in [("prepare", &prepare), ("build", &build), ("check", &check)] {
        assert!(
            body.contains(&"export RUSTUP_TOOLCHAIN=stable".to_owned()),
            "{name}()"
        );
        assert!(
            body.iter().all(|c| !c.contains("--all-features")),
            "{name}()"
        );
    }
    for (name, body) in [("build", &build), ("check", &check)] {
        assert!(
            body.contains(&"export CARGO_TARGET_DIR=target".to_owned()),
            "{name}()"
        );
    }
}

/// The programs the package ships are made of the product's crates alone: every workspace crate
/// that a crate `build()` builds names in its dependencies or build dependencies, and every crate
/// those name in turn, is one of these eleven. Test support, the end-to-end and package tests,
/// the dev manifest and the dev tools are only ever dev-dependencies of them, which Cargo builds
/// for tests alone (the Cargo Book, Specifying Dependencies, Development dependencies), so none of
/// their code reaches a user's PC. A new crate in a shipped program fails here until this list and
/// AGENTS.md's layout say so.
#[test]
fn the_programs_that_ship_are_made_of_the_product_s_crates_alone() {
    let programs: BTreeSet<String> = installed()
        .into_iter()
        .filter(|(_, kind, _, _)| kind == "program")
        .map(|(path, _, _, _)| path.rsplit('/').next().expect("a name").to_owned())
        .collect();
    let root = packaging("..").canonicalize().expect("the repository");
    let workspace: toml::Table = fs::read_to_string(root.join("Cargo.toml"))
        .expect("the workspace's Cargo.toml")
        .parse()
        .expect("TOML");
    let inherited = workspace
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(toml::Value::as_table);
    let manifests = workspace_manifests();
    let mut linked = BTreeSet::new();
    let mut todo: Vec<String> = crates_of(&programs).into_iter().collect();
    while let Some(name) = todo.pop() {
        if !linked.insert(name.clone()) {
            continue;
        }
        let (dir, manifest) = manifests
            .iter()
            .find(|(_, manifest)| package_name(manifest) == name)
            .unwrap_or_else(|| panic!("{name} is a workspace member"));
        // `[dependencies]` and `[build-dependencies]`, also under each `[target.<cfg>]`.
        let mut tables: Vec<&toml::Table> = Vec::new();
        let targets = manifest
            .get("target")
            .and_then(toml::Value::as_table)
            .into_iter()
            .flat_map(|targets| targets.values().filter_map(toml::Value::as_table));
        for table in std::iter::once(manifest).chain(targets) {
            for kind in ["dependencies", "build-dependencies"] {
                tables.extend(table.get(kind).and_then(toml::Value::as_table));
            }
        }
        for (key, spec) in tables.into_iter().flatten() {
            // A path of the crate's own, or one the workspace's own dependencies give it.
            let path = match spec.get("path").and_then(toml::Value::as_str) {
                Some(path) => Some(dir.join(path)),
                None if spec.get("workspace").and_then(toml::Value::as_bool) == Some(true) => {
                    inherited
                        .and_then(|deps| deps.get(key))
                        .and_then(|dep| dep.get("path"))
                        .and_then(toml::Value::as_str)
                        .map(|path| root.join(path))
                }
                None => None,
            };
            let Some(path) = path else { continue };
            let path = path.canonicalize().expect("a path dependency's folder");
            let (_, dependency) = manifests
                .iter()
                .find(|(dir, _)| *dir == path)
                .unwrap_or_else(|| panic!("{name}: {key} is a workspace member"));
            todo.push(package_name(dependency));
        }
    }
    let product: BTreeSet<String> = [
        "odc-app",
        "odc-audio",
        "odc-boot",
        "odc-device",
        "odc-gpu-rank",
        "odc-ipc",
        "odc-metrics",
        "odc-protocol",
        "odc-render",
        "odc-sensors",
        "odc-service",
    ]
    .map(str::to_owned)
    .into();
    assert_eq!(linked, product);
}

/// The PKGBUILD's fields: the release's signed tag through git, `v` and the version, a plain
/// `major.minor.patch` (0.1.z the alpha, 0.9.z the beta, 1.0.0 the first release; owner,
/// 2026-11-11), with no `pkgver()` (a release candidate is built from a temporary copy), and the
/// scriptlets' file; `.SRCINFO` holds the same version and dependencies.
#[test]
fn the_pkgbuild_builds_the_signed_tag() {
    let text = arch("PKGBUILD");
    assert_eq!(variable(&text, "pkgname"), "opendeepcool");
    assert_eq!(variable(&text, "arch"), "('x86_64')");
    assert_eq!(variable(&text, "license"), "('MIT')");
    assert_eq!(variable(&text, "install"), "opendeepcool.install");
    assert_eq!(variable(&text, "makedepends"), "('cargo' 'git')");
    // The programs check()'s tests run that neither `depends` nor base-devel's own dependencies
    // bring, since a clean chroot holds only base-devel (makechrootpkg(1)): `xmllint` (here, the
    // D-Bus and polkit files) and `setpriv` (the test kit's accessibility bus).
    assert_eq!(variable(&text, "checkdepends"), "('libxml2' 'util-linux')");
    // One package, so `pacman -R opendeepcool` removes everything: no split debug package
    // (owner, 2026-11-16), and no other option that changes what makepkg builds or strips.
    assert_eq!(variable(&text, "options"), "('!debug')");
    assert!(
        !text.contains("pkgname=("),
        "no split packages: pkgname is one name"
    );
    assert!(!text.contains("pkgver()"), "no pkgver()");
    assert_eq!(
        variable(&text, "source"),
        "(\"$pkgname::git+$url.git?signed#tag=v$pkgver\")"
    );
    let pkgver = variable(&text, "pkgver");
    let parts: Vec<&str> = pkgver.split('.').collect();
    assert!(
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())),
        "{pkgver}: major.minor.patch, digits only, so git, Cargo and pacman agree"
    );
    let srcinfo = arch(".SRCINFO");
    assert!(srcinfo.contains(&format!("\tpkgver = {pkgver}\n")));
    assert!(srcinfo.contains("\toptions = !debug\n"));
    assert_eq!(
        srcinfo.matches("pkgname = ").count(),
        1,
        ".SRCINFO names one package"
    );
    let depends: Vec<String> = text
        .split("depends=(\n")
        .nth(1)
        .and_then(|rest| rest.split("\n)").next())
        .expect("depends=( … )")
        .lines()
        .map(|line| line.trim().trim_matches('\'').to_owned())
        .collect();
    let listed: Vec<String> = srcinfo
        .lines()
        .filter_map(|line| line.strip_prefix("\tdepends = "))
        .map(str::to_owned)
        .collect();
    assert_eq!(listed, depends);
}

/// One version everywhere (Phase 13 plan, Task 3): the workspace's, which every member inherits
/// and none sets for itself, is the PKGBUILD's `pkgver` and `.SRCINFO`'s. The changelog follows
/// Keep a Changelog 1.1.0: one `[Unreleased]` section first, then `[x.y.z] - YYYY-MM-DD` ones
/// (each maybe ` [YANKED]`) from the newest down, each change under one of its six kinds; once a
/// version is dated, the newest is the workspace's. Before the first release none is, and the
/// guard checks each release tag itself (Task 5).
#[test]
fn one_version_everywhere() {
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        variable(&arch("PKGBUILD"), "pkgver"),
        version,
        "the PKGBUILD's pkgver"
    );
    assert!(
        arch(".SRCINFO").contains(&format!("\tpkgver = {version}\n")),
        ".SRCINFO's pkgver is {version}"
    );
    for (dir, manifest) in workspace_manifests() {
        let inherited = manifest
            .get("package")
            .and_then(|package| package.get("version"))
            .and_then(|v| v.get("workspace"))
            .and_then(toml::Value::as_bool);
        assert_eq!(
            inherited,
            Some(true),
            "{}: version.workspace = true",
            dir.display()
        );
    }
    let changelog = fs::read_to_string(packaging("../CHANGELOG.md")).expect("CHANGELOG.md");
    let mut unreleased = 0;
    let mut released: Vec<([u64; 3], &str)> = Vec::new();
    for line in changelog.lines() {
        if let Some(kind) = line.strip_prefix("### ") {
            assert!(
                [
                    "Added",
                    "Changed",
                    "Deprecated",
                    "Removed",
                    "Fixed",
                    "Security"
                ]
                .contains(&kind),
                "{line}: one of Keep a Changelog's six kinds of change"
            );
        }
        let Some(heading) = line.strip_prefix("## ") else {
            continue;
        };
        if heading == "[Unreleased]" {
            assert!(
                unreleased == 0 && released.is_empty(),
                "one [Unreleased] section, first"
            );
            unreleased += 1;
            continue;
        }
        let heading = heading.strip_suffix(" [YANKED]").unwrap_or(heading);
        let (number, date) = heading
            .strip_prefix('[')
            .and_then(|rest| rest.split_once("] - "))
            .unwrap_or_else(|| panic!("{line}: [x.y.z] - YYYY-MM-DD"));
        let parts: Vec<u64> = number
            .split('.')
            .map(|part| {
                assert!(
                    !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()),
                    "{line}: x.y.z, digits only"
                );
                part.parse().expect("a number")
            })
            .collect();
        let number: [u64; 3] = parts.try_into().unwrap_or_else(|_| panic!("{line}: x.y.z"));
        let (year, month, day) = (date.get(..4), date.get(5..7), date.get(8..));
        assert!(
            date.len() == 10
                && date.as_bytes()[4] == b'-'
                && date.as_bytes()[7] == b'-'
                && [year, month, day]
                    .iter()
                    .all(|p| p.is_some_and(|p| p.bytes().all(|b| b.is_ascii_digit())))
                && month
                    .and_then(|m| m.parse::<u8>().ok())
                    .is_some_and(|m| (1..=12).contains(&m))
                && day
                    .and_then(|d| d.parse::<u8>().ok())
                    .is_some_and(|d| (1..=31).contains(&d)),
            "{line}: a date, YYYY-MM-DD"
        );
        if let Some((newer, newer_date)) = released.last() {
            assert!(
                number < *newer && date <= *newer_date,
                "{line}: the newest version first"
            );
        }
        released.push((number, date));
    }
    assert_eq!(unreleased, 1, "an [Unreleased] section");
    if let Some((newest, _)) = released.first() {
        assert_eq!(
            newest.map(|p| p.to_string()).join("."),
            version,
            "the newest release in the changelog is the workspace's version"
        );
    }
}

/// The scriptlets enable, start, restart and reload nothing. OpenDeepCool's units are stopped
/// and disabled only in `pre_remove`; `post_remove` runs no `systemctl` at all.
#[test]
fn the_scriptlets_enable_and_start_nothing() {
    let text = arch("opendeepcool.install");
    // The install message prints its commands as text, between `cat <<'EOF'` and `EOF`.
    let mut message = false;
    let run: Vec<&str> = text
        .lines()
        .filter(|line| {
            let inside = message;
            if line.trim_start().starts_with("cat <<'EOF'") {
                message = true;
            } else if *line == "EOF" {
                message = false;
            }
            !inside
        })
        .collect();
    for word in [
        "enable", "start", "restart", "reload", "--now", "preset", "link", "mask",
    ] {
        for line in run
            .iter()
            .filter(|l| l.trim_start().starts_with("systemctl"))
        {
            assert!(
                !line.split_whitespace().any(|w| w == word),
                "{line}: the scriptlets never {word}"
            );
        }
    }
    let code = run.join("\n");
    let systemctl = |name: &str| -> Vec<String> {
        commands(&function(&code, name))
            .into_iter()
            .filter(|line| line.starts_with("systemctl"))
            .collect()
    };
    for name in [
        "post_install",
        "post_remove",
        "_odc_power_counters",
        "_odc_lp360",
        "_odc_cooler_nodes",
        "_odc_overrides",
    ] {
        assert!(systemctl(name).is_empty(), "{name}()");
    }
    let message: String = function(&text, "post_install").join("\n");
    for command in [
        "sudo systemctl enable --now opendeepcool.service",
        "sudo systemctl --global enable opendeepcool-audio.service",
        "systemctl --user start opendeepcool-audio.service",
    ] {
        assert!(
            message.contains(command),
            "the install message prints {command}"
        );
    }
}
