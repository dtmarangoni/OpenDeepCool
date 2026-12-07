//! The two steps that run as root, through `pkexec`: `install-root` and `remove-root`. They copy
//! files, run the listed system tools and keep the manifest; they never build (solution review
//! P5-03).

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, chown};
use std::path::{Path, PathBuf};

use odc_manifest::{Entry, GROUP, Manifest, SystemHost, UNIT, USER, USER_UNIT};

use crate::system::{
    APP_FILES, BINARIES, DIRS, FILES, Install, RECONNECT_RULE, SERVICE_FILES, Tool, effective_uid,
    lp360_node, lp360_nodes, lp360_usb_device, package_zones, user_name,
};

/// Refuses to run unless the effective user is root.
pub fn require_root(euid: u32) -> Result<(), String> {
    if euid == 0 {
        Ok(())
    } else {
        Err("this step runs as root, through `odc-dev setup` or `odc-dev teardown`".into())
    }
}

/// Copies `file` from the checkout with `mode`, unless it's there already, and records it.
fn install(manifest: &mut Manifest, repo: &Path, file: &Install, mode: u32) -> Result<(), String> {
    let source = repo.join(file.source);
    let content = fs::read(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    let target = Path::new(file.target);
    if fs::read(target).is_ok_and(|current| current == content) {
        println!("{}: up to date", file.target);
    } else {
        write_atomic(target, &content, mode)?;
        println!("installed {}", file.target);
    }
    record(manifest, Entry::file(file.target)?)
}

/// Installs the dev copies of the udev rule, the sysusers file and the reconnect rule, adds the
/// user who ran `odc-dev setup` to the group, and from Phase 7 installs the dev copy of the
/// display service, enabled at boot and started (Phase 7 plan, Task 8). Each step is recorded in
/// the manifest, in the order that lets the teardown undo it backwards: the service stops first,
/// then its saved data, its account, its files and its folders go. Run it again and it changes
/// only what differs; what the hand-made setup of 2026-10-24 already has, it takes over.
pub fn install_root(repo: &Path) -> Result<(), String> {
    require_root(effective_uid()?)?;
    let uid = std::env::var("PKEXEC_UID")
        .ok()
        .and_then(|u| u.parse::<u32>().ok())
        .ok_or("PKEXEC_UID isn't set: run `odc-dev setup` instead")?;
    let user = user_name(uid)?;
    let member = Entry::member(&user)?;
    let mut manifest = load_manifest()?.unwrap_or_default();
    // This step never builds (P5-03): the user's side did.
    for binary in &BINARIES {
        let source = repo.join(binary.source);
        if !source.is_file() {
            return Err(format!(
                "{} isn't built: run `odc-dev setup`, which builds it first",
                source.display()
            ));
        }
    }

    for file in &FILES {
        install(&mut manifest, repo, file, 0o644)?;
    }
    for dir in DIRS {
        let path = Path::new(dir);
        if !path.is_dir() {
            fs::create_dir(path).map_err(|e| format!("{dir}: {e}"))?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{dir}: {e}"))?;
            record(&mut manifest, Entry::dir(dir)?)?;
            println!("created {dir}");
        }
    }
    for binary in &BINARIES {
        install(&mut manifest, repo, binary, 0o755)?;
    }
    for file in SERVICE_FILES.iter().chain(&APP_FILES) {
        install(&mut manifest, repo, file, 0o644)?;
    }

    // The sysusers file makes the service's account, and the group with it.
    let had_user = Tool::Getent.output(&["passwd", USER])?.is_some();
    Tool::SystemdSysusers.run(&[FILES[0].target])?;
    let members = odc_manifest::group_entry(GROUP)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("systemd-sysusers didn't create the group {GROUP}"))?
        .1;
    record(&mut manifest, Entry::Group)?;
    if !had_user {
        if Tool::Getent.output(&["passwd", USER])?.is_none() {
            return Err(format!("systemd-sysusers didn't create the user {USER}"));
        }
        record(&mut manifest, Entry::User)?;
        println!("created the user {USER}");
    }
    if members.contains(&user) {
        println!("{user} is in {GROUP} already");
    } else {
        Tool::Gpasswd.run(&["-a", &user, GROUP])?;
        println!("added {user} to {GROUP}: it takes effect at the next login");
    }
    record(&mut manifest, member)?;

    Tool::Udevadm.run(&["control", "--reload"])?;
    retrigger()?;

    // The bus reads the new policy, polkit the new actions, systemd the new units; then the
    // service starts at once and at every boot, pulling the GPU rank helper in while no ranking
    // exists.
    reload_policies_and_units()?;
    record(&mut manifest, Entry::State)?;
    Tool::Systemctl.run(&["enable", UNIT])?;
    record(&mut manifest, Entry::Enabled)?;
    Tool::Systemctl.run(&["restart", UNIT])?;
    println!("enabled and (re)started {UNIT}");
    // The sound helper starts at every user's login (Phase 9 plan, Task 4); the user's side of
    // setup starts it in the session that ran it.
    Tool::Systemctl.run(&["--global", "enable", USER_UNIT])?;
    record(&mut manifest, Entry::EnabledForEveryUser)?;
    println!("enabled {USER_UNIT} for every user");
    Ok(())
}

/// The root step of `setup --test-access` (Phase 11 plan, Task 7): the installed package's tests
/// need the user in the package's group, and the dev-only reconnect rule, and nothing else. It
/// records only those two, so `teardown` removes only those. There's no group entry, because the
/// group belongs to the package: `teardown` never deletes it, and the package's removal does.
/// It refuses while a full development copy is installed, whose files in `/etc` would override
/// the package's.
pub fn test_access_root(repo: &Path) -> Result<(), String> {
    require_root(effective_uid()?)?;
    let uid = std::env::var("PKEXEC_UID")
        .ok()
        .and_then(|u| u.parse::<u32>().ok())
        .ok_or("PKEXEC_UID isn't set: run `odc-dev setup --test-access` instead")?;
    let user = user_name(uid)?;
    let member = Entry::member(&user)?;
    let mut manifest = load_manifest()?.unwrap_or_default();
    only_test_access(&manifest)?;
    let (_, members) = odc_manifest::group_entry(GROUP)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("there's no group {GROUP}: install the package first"))?;

    install(&mut manifest, repo, RECONNECT_RULE, 0o644)?;
    if members.contains(&user) {
        println!("{user} is in {GROUP} already");
    } else {
        Tool::Gpasswd.run(&["-a", &user, GROUP])?;
        println!("added {user} to {GROUP}: it takes effect at the next login");
    }
    record(&mut manifest, member)?;
    Tool::Udevadm.run(&["control", "--reload"])?;
    retrigger()
}

/// Refuses a manifest that lists more than the test access makes: the reconnect rule and a
/// membership. Anything else is a development copy, which must go first.
pub fn only_test_access(manifest: &Manifest) -> Result<(), String> {
    let others = manifest
        .entries()
        .iter()
        .filter(|entry| match entry {
            Entry::File(path) => path != Path::new(RECONNECT_RULE.target),
            Entry::Member(_) => false,
            _ => true,
        })
        .count();
    if others == 0 {
        Ok(())
    } else {
        Err(format!(
            "{} lists {others} entries that aren't the test access: a development copy is \
             installed, and its files in /etc would override the package's. Nothing was \
             changed. Run `odc-dev teardown` first",
            odc_manifest::PATH
        ))
    }
}

/// Tells the system bus to read its policies again (the bus driver's `ReloadConfig`), polkit its
/// actions, and systemd its units. polkitd didn't read the actions file put into
/// `/etc/polkit-1/actions`, a folder made after it started, until it reloaded (seen on the
/// development PC, 2026-11-04). Its reload, SIGHUP, reads every action again (polkitd.c,
/// `on_sighup`); `try-reload-or-restart` does nothing while polkit isn't running (systemctl(1)).
fn reload_policies_and_units() -> Result<(), String> {
    Tool::Busctl.run(&[
        "call",
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "ReloadConfig",
    ])?;
    Tool::Systemctl.run(&["try-reload-or-restart", "polkit.service"])?;
    Tool::Systemctl.run(&["daemon-reload"])
}

/// The cooler's nodes this teardown gives back to the kernel's root:root 0600 itself, before the
/// account and the group go (plan D14, Q9): udev keeps a node's group and mode once no rule sets
/// them, so its reload after the rule's removal can't. Only when the manifest lists the group,
/// which the teardown deletes; the test access leaves the package's group and rule alone. Then
/// each of the cooler's nodes still in the group, whose number `gid` gives (`None` once the group
/// is gone), so a node an administrator's own rule gave another group stays as it is.
fn nodes_to_reset(
    manifest: &Manifest,
    gid: impl FnOnce() -> Result<Option<u32>, String>,
    sys: &Path,
    dev: &Path,
) -> Result<Vec<PathBuf>, String> {
    if !manifest.contains(&Entry::Group) {
        return Ok(Vec::new());
    }
    let Some(gid) = gid()? else {
        return Ok(Vec::new());
    };
    Ok(lp360_nodes(sys, dev)
        .into_iter()
        .filter(|node| fs::metadata(node).is_ok_and(|meta| meta.gid() == gid))
        .collect())
}

/// Removes what the manifest lists, checked whole first, and gives back to root what udev's
/// rules changed on the devices, which a re-trigger can't: the cooler's nodes before the account
/// and the group go, the USB switch and the power counters once the rules are gone. The manifest
/// stays when something couldn't be removed, so a second run can finish.
pub fn remove_root() -> Result<(), String> {
    require_root(effective_uid()?)?;
    let Some(manifest) = load_manifest()? else {
        println!(
            "no dev manifest at {}: nothing to remove",
            odc_manifest::PATH
        );
        return Ok(());
    };
    let group = || {
        odc_manifest::group_entry(GROUP)
            .map(|entry| entry.map(|(gid, _)| gid))
            .map_err(|e| format!("the group {GROUP}: {e}"))
    };
    for node in nodes_to_reset(&manifest, group, Path::new("/sys"), Path::new("/dev"))? {
        chown(&node, Some(0), Some(0))
            .and_then(|()| fs::set_permissions(&node, fs::Permissions::from_mode(0o600)))
            .map_err(|e| format!("{}: {e}", node.display()))?;
        println!("reset {}", node.display());
    }
    let failures = manifest.remove_all(&mut SystemHost);
    reload_policies_and_units()?;
    Tool::Udevadm.run(&["control", "--reload"])?;
    if let Some(usb) = lp360_usb_device() {
        // A re-trigger can't take back the reconnect rule's chgrp and chmod: reset the switch to
        // the kernel's root:root 0644.
        let authorized = usb.join("authorized");
        chown(&authorized, Some(0), Some(0))
            .and_then(|()| fs::set_permissions(&authorized, fs::Permissions::from_mode(0o644)))
            .map_err(|e| format!("{}: {e}", authorized.display()))?;
        println!("reset {}", authorized.display());
    }
    for zone in package_zones() {
        // Likewise for the CPU power line: give each package counter's group back to root and
        // take the group's read away (Phase 6 plan, Task 6).
        let energy = zone.join("energy_uj");
        fs::metadata(&energy)
            .and_then(|meta| {
                chown(&energy, None, Some(0))?;
                let mode = meta.mode() & 0o7777 & !0o040;
                fs::set_permissions(&energy, fs::Permissions::from_mode(mode))
            })
            .map_err(|e| format!("{}: {e}", energy.display()))?;
        println!("reset {}", energy.display());
    }
    retrigger()?;
    if !failures.is_empty() {
        return Err(format!(
            "{} entries couldn't be removed; {} stays for a second run",
            failures.len(),
            odc_manifest::PATH
        ));
    }
    let path = Path::new(odc_manifest::PATH);
    fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(dir) = path.parent() {
        fs::remove_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    println!("removed {}", odc_manifest::PATH);
    Ok(())
}

/// The manifest, checked whole; `None` when there isn't one.
fn load_manifest() -> Result<Option<Manifest>, String> {
    match fs::read_to_string(odc_manifest::PATH) {
        Ok(text) => Manifest::parse(&text)
            .map(Some)
            .map_err(|r| format!("{}: {r}; nothing was changed", odc_manifest::PATH)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", odc_manifest::PATH)),
    }
}

/// Adds an entry the manifest doesn't have yet, and saves it at once, so even a setup that stops
/// halfway can be torn down.
fn record(manifest: &mut Manifest, entry: Entry) -> Result<(), String> {
    if manifest.contains(&entry) {
        return Ok(());
    }
    manifest.push(entry)?;
    let path = Path::new(odc_manifest::PATH);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    write_atomic(path, manifest.render().as_bytes(), 0o644)
}

/// Writes a file whole or not at all: a hidden temporary file beside it, then a rename.
fn write_atomic(target: &Path, content: &[u8], mode: u32) -> Result<(), String> {
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{} has no file name", target.display()))?;
    let temporary = target.with_file_name(format!(".{name}.odc-dev"));
    let write = || -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&temporary)?;
        file.write_all(content)?;
        file.sync_all()?;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(mode))?;
        fs::rename(&temporary, target)
    };
    write().map_err(|e| {
        let _ = fs::remove_file(&temporary);
        format!("{}: {e}", target.display())
    })
}

/// Sends the cooler's hidraw node and USB device, and the CPU's package energy zones, through
/// udev's rules again, so a change of access takes effect at once.
fn retrigger() -> Result<(), String> {
    let node = lp360_node()?;
    let usb = lp360_usb_device();
    if let Some(node) = &node {
        let path = node.sysfs.to_string_lossy();
        Tool::Udevadm.run(&["trigger", "--settle", "--action=change", &path])?;
    }
    if let Some(usb) = &usb {
        let path = usb.to_string_lossy();
        Tool::Udevadm.run(&["trigger", "--settle", "--action=add", &path])?;
    }
    if node.is_none() && usb.is_none() {
        println!("no LP360 attached: the rules apply when it's plugged in");
    }
    let zones = package_zones();
    for zone in &zones {
        let path = zone.to_string_lossy();
        Tool::Udevadm.run(&["trigger", "--settle", "--action=change", &path])?;
    }
    if zones.is_empty() {
        println!("no RAPL package zones: the CPU power line has nothing to apply to");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use odc_testkit::fake_tree::FakeTree;

    #[test]
    fn the_root_steps_refuse_to_run_without_root() {
        assert!(require_root(0).is_ok());
        assert!(require_root(1000).is_err());
    }

    fn manifest(text: &str) -> Manifest {
        Manifest::parse(text).expect("a manifest")
    }

    #[test]
    fn the_test_access_takes_no_manifest_but_its_own() {
        let rule = "file /etc/udev/rules.d/71-opendeepcool-dev-reconnect.rules\n";
        let member = "member opendeepcool someone\n";
        assert!(only_test_access(&Manifest::default()).is_ok());
        assert!(only_test_access(&manifest(&format!("{rule}{member}"))).is_ok());
        assert!(only_test_access(&manifest(rule)).is_ok());
        // A development copy's entries each refuse it: another file, the group, the account,
        // the saved data, an enabled unit.
        for other in [
            "file /etc/udev/rules.d/70-opendeepcool.rules\n",
            "group opendeepcool\n",
            "user opendeepcool\n",
            "state /var/lib/opendeepcool\n",
            "enabled opendeepcool.service\n",
            "enabled-for-every-user opendeepcool-audio.service\n",
            "dir /etc/dbus-1\n",
        ] {
            let refused =
                only_test_access(&manifest(&format!("{rule}{member}{other}"))).expect_err(other);
            assert!(refused.contains("odc-dev teardown"), "{refused}");
            assert!(refused.contains("Nothing was changed"), "{refused}");
        }
    }

    /// A fresh fake tree for `name` in the build's own `tmp` folder, where `CARGO_TARGET_TMPDIR`
    /// puts the integration tests' files: a unit test's program is
    /// `<target>/<profile>/deps/<name>`.
    fn tree(name: &str) -> FakeTree {
        let program = std::env::current_exe().expect("the test program's path");
        let target = program.ancestors().nth(3).expect("the build's folder");
        FakeTree::create(target.join("tmp").join(format!("odc-dev-{name}"))).expect("a fake tree")
    }

    /// The teardown gives back to root, before the account and the group go, each node of the
    /// cooler still in the group, found as the udev rule finds it, when it deletes the group
    /// (plan D14, Q9). Not another device's node, nor the IDs split between a hub and the
    /// device behind it, nor a node not made yet, nor one in another group; nothing once the
    /// group is gone, and nothing for the test access, which keeps the package's group, whose
    /// number it doesn't even look up.
    #[test]
    fn the_teardown_gives_the_coolers_nodes_back_to_root_when_it_deletes_the_group() {
        let tree = tree("nodes");
        let hub = "pci0000:00/0000:00:0a.0/usb1";
        // The root hub, and a hub with the cooler's vendor ID on port 3.
        for (device, vendor, product) in [
            (hub.to_owned(), "f00d", "0002"),
            (format!("{hub}/1-3"), "3633", "0001"),
        ] {
            tree.file(
                format!("sys/devices/{device}/idVendor"),
                format!("{vendor}\n"),
            )
            .expect("idVendor");
            tree.file(
                format!("sys/devices/{device}/idProduct"),
                format!("{product}\n"),
            )
            .expect("idProduct");
        }
        let hid = |usb: &str, vendor: &str, product: &str, number: u32| {
            tree.usb_hid(&format!("{hub}/{usb}"), vendor, product, number, "")
                .expect("a hidraw node")
        };
        // The cooler on a root hub's port and behind a hub.
        let mut cooler = vec![
            hid("1-6", "3633", "000c", 7),
            hid("1-3/1-3.4", "3633", "000c", 12),
        ];
        cooler.sort();
        // The cooler, its node not made yet.
        hid("1-4", "3633", "000c", 9);
        tree.remove("dev/hidraw9").expect("node 9 gone");
        // The cooler's product ID behind the hub that has its vendor ID: two devices, not the
        // cooler. Another product of the cooler's vendor, and another vendor's device.
        hid("1-3/1-3.2", "beef", "000c", 5);
        hid("1-2", "3633", "000b", 2);
        hid("1-1", "beef", "0001", 0);
        let (sys, dev) = (tree.root().join("sys"), tree.root().join("dev"));
        let ours = fs::metadata(&cooler[0]).expect("a node").gid();
        let full = manifest(
            "file /etc/udev/rules.d/70-opendeepcool.rules\ngroup opendeepcool\n\
             user opendeepcool\n",
        );
        let reset = |gid: Option<u32>| nodes_to_reset(&full, || Ok(gid), &sys, &dev);
        assert_eq!(reset(Some(ours)), Ok(cooler));
        // The nodes in another group, an administrator's; and the group gone already.
        assert_eq!(reset(Some(ours.wrapping_add(1))), Ok(Vec::new()));
        assert_eq!(reset(None), Ok(Vec::new()));
        let access = manifest(
            "file /etc/udev/rules.d/71-opendeepcool-dev-reconnect.rules\n\
             member opendeepcool someone\n",
        );
        let looked_up = nodes_to_reset(&access, || panic!("the group was looked up"), &sys, &dev);
        assert_eq!(looked_up, Ok(Vec::new()));
    }
}
