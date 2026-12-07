use super::*;

use odc_testkit::fake_tree::FakeTree;
use odc_testkit::fixtures::{rapl, rapl_mmio};

/// The removal gives back to root what the udev rule changed on the devices, which a udev reload
/// can't, before the account and the group go (plan D14, Q9): each CPU package counter's group
/// and read, and each node of the cooler still in OpenDeepCool's group, back to the kernel's
/// root:root 0600. It finds the cooler as the rule does, never by number: a hidraw device whose
/// own device or a parent has both of the cooler's IDs. A cooler node an administrator's rule
/// gave another group, another device's node in the group, the IDs split between a hub and the
/// device behind it, and a node not made yet are left as they are. In a chroot, whose `/sys` and
/// `/dev` are the host's, no device is touched.
#[test]
fn the_removal_gives_the_devices_back_to_root_before_the_account_goes() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("packaging-post-remove");
    fs::create_dir_all(&root).expect("the fake tree's folder");
    // Canonical, as the walk up from each node compares its physical path with the tree's.
    let root = root.canonicalize().expect("the fake tree's folder");
    let tree = FakeTree::create(&root).expect("a fake tree");
    rapl(
        &tree,
        &[
            ("intel-rapl:0", "package-0", 11, 1_000),
            ("intel-rapl:0:0", "core", 12, 1_000),
            ("intel-rapl:1", "package-1", 13, 1_000),
        ],
    )
    .expect("RAPL zones");
    rapl_mmio(&tree, 14, 1_000).expect("an MMIO zone");
    let ours = "opendeepcool";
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
    let hid = |usb: &str, vendor: &str, product: &str, number: u32, group: &str| {
        tree.usb_hid(&format!("{hub}/{usb}"), vendor, product, number, group)
            .expect("a hidraw node")
    };
    // The cooler on a root hub's port and behind a hub: both nodes go back to root.
    hid("1-6", "3633", "000c", 7, ours);
    hid("1-3/1-3.4", "3633", "000c", 12, ours);
    // The cooler, whose node an administrator's rule gave its own group; and one not made yet.
    hid("1-5", "3633", "000c", 3, "admins");
    hid("1-4", "3633", "000c", 9, ours);
    tree.remove("dev/hidraw9").expect("node 9 gone");
    // The cooler's product ID behind the hub that has its vendor ID: two devices, not the cooler.
    hid("1-3/1-3.2", "beef", "000c", 5, ours);
    // Another product of the cooler's vendor, and another vendor's device.
    hid("1-2", "3633", "000b", 2, ours);
    hid("1-1", "beef", "0001", 0, ours);
    let (sys, dev) = (root.join("sys"), root.join("dev"));
    let mut wanted = Vec::new();
    for zone in ["intel-rapl:0", "intel-rapl:1"] {
        let counter = sys.join("class/powercap").join(zone).join("energy_uj");
        wanted.push(format!("chgrp root {}", counter.display()));
        wanted.push(format!("chmod g-r {}", counter.display()));
    }
    // In the shell's C-locale glob order.
    for node in ["hidraw12", "hidraw7"] {
        wanted.push(format!("chown root:root {}", dev.join(node).display()));
        wanted.push(format!("chmod 0600 {}", dev.join(node).display()));
    }
    let account = [
        "rm -rf /var/lib/opendeepcool",
        "userdel opendeepcool",
        "groupdel opendeepcool",
    ];
    wanted.extend(account.map(str::to_owned));
    assert_eq!(post_remove_runs(false, &root), wanted);
    assert_eq!(post_remove_runs(true, &root), account.map(str::to_owned));
}

/// The removal undoes every change made to OpenDeepCool's units and files under its names
/// (owner, 2026-11-11): first the files an administrator made (copies, masks and drop-ins, and
/// same-named overrides), since `systemctl disable` skips a masked unit, then every link to the
/// units. In a chroot nothing in `/run` is touched, nor is the service stopped; and the service
/// is stopped only where systemd runs.
#[test]
fn the_removal_undoes_every_change_under_opendeepcools_names() {
    let names = |folder: &str| -> String {
        installed()
            .into_iter()
            .filter_map(|(path, ..)| {
                path.strip_prefix(folder)
                    .filter(|name| !name.contains('/'))
                    .map(str::to_owned)
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (system, user) = (
        names("/usr/lib/systemd/system/"),
        names("/usr/lib/systemd/user/"),
    );
    for (chroot, booted) in [(false, true), (false, false), (true, false), (true, true)] {
        let runs = pre_remove_runs(chroot, booted);
        let removed: BTreeSet<String> = runs
            .iter()
            .filter_map(|line| line.strip_prefix("rm -rfv "))
            .flat_map(|paths| paths.split(' ').map(str::to_owned))
            .collect();
        assert_eq!(removed, overrides(chroot), "chroot {chroot}");
        let mut wanted = Vec::new();
        if !chroot && booted {
            wanted.push("systemctl stop opendeepcool.service".to_owned());
        }
        wanted.push(format!("systemctl -q --global disable {user}"));
        wanted.push(format!("systemctl -q disable {system}"));
        if !chroot {
            wanted.push(format!("systemctl -q --global --runtime disable {user}"));
            wanted.push(format!("systemctl -q --runtime disable {system}"));
        }
        let rest: Vec<String> = runs
            .iter()
            .filter(|line| !line.starts_with("rm -rfv "))
            .cloned()
            .collect();
        assert_eq!(rest, wanted, "chroot {chroot}, booted {booted}");
        // The stop comes before anything is removed, and every removal before the links.
        let first_link = runs.iter().position(|l| l.contains(" disable ")).unwrap();
        let last_rm = runs.iter().rposition(|l| l.starts_with("rm ")).unwrap();
        assert!(last_rm < first_link, "{runs:#?}");
        if !chroot && booted {
            assert!(runs[0].starts_with("systemctl stop"), "{runs:#?}");
        }
    }
}

/// The restart hook: after an upgrade of this package, systemd's own script restarts the service
/// if it runs; its file name sorts after systemd's numbered hooks and `dbus-reload.hook`, and,
/// on an Arch system, after every systemd and D-Bus hook installed (alpm-hooks(5): hooks run in
/// the alphabetical order of their file names).
#[test]
fn the_restart_hook_runs_after_systemds_and_dbus_s() {
    let hooks: Vec<String> = fs::read_dir(packaging("arch/hooks"))
        .expect("packaging/arch/hooks")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(hooks, ["opendeepcool-restart.hook"]);
    let name = hooks[0].as_str();
    let text = arch(&format!("hooks/{name}"));
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    assert_eq!(
        lines,
        [
            "[Trigger]",
            "Operation = Upgrade",
            "Type = Package",
            "Target = opendeepcool",
            "[Action]",
            "Description = Restart a running opendeepcool.service",
            "When = PostTransaction",
            "Exec = /usr/share/libalpm/scripts/systemd-hook restart opendeepcool.service",
        ]
    );
    // systemd's hooks are numbered; D-Bus's is `dbus-reload.hook`.
    for before in ["99-", "dbus-reload.hook"] {
        assert!(name > before, "{name} runs before {before}…");
    }
    if let Ok(hooks) = fs::read_dir("/usr/share/libalpm/hooks") {
        for hook in hooks.flatten() {
            let other = hook.file_name().to_string_lossy().into_owned();
            if other.contains("systemd") || other.contains("dbus") {
                assert!(name > other.as_str(), "{other} runs after {name}");
            }
        }
    }
}

/// The package sources' own license is the 0BSD text Arch publishes for them, word for word
/// (Arch package guidelines, Package sources licenses; AUR submission guidelines).
#[test]
fn the_package_sources_license_is_arch_s_0bsd() {
    assert_eq!(
        arch("LICENSE"),
        "Copyright Arch Linux Contributors\n\
         \n\
         Permission to use, copy, modify, and/or distribute this software for\n\
         any purpose with or without fee is hereby granted.\n\
         \n\
         THE SOFTWARE IS PROVIDED “AS IS” AND THE AUTHOR DISCLAIMS ALL\n\
         WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES\n\
         OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE\n\
         FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY\n\
         DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN\n\
         AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT\n\
         OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.\n"
    );
}
