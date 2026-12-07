//! What the dev tool needs from the system: who runs it, the system tools it may start, the files
//! it installs, the cooler's device files and the CPU's energy counters, from Phase 7 the dev
//! copy of the display service (Phase 7 plan, Task 8), and from Phase 9 the sound helper's
//! user unit (Phase 9 plan, Task 4).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use odc_device::{HidrawConnector, HidrawNode};
use odc_testkit::sysfs::{LP360_PRODUCT, LP360_VENDOR, usb_device};

/// The system tools the dev tool may start, by full path and without a shell: never `cargo` or
/// any build (solution review P5-03). `pacman` is the user's side's, for the package query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    SystemdSysusers,
    Udevadm,
    Gpasswd,
    Getent,
    Systemctl,
    Busctl,
    Pacman,
}

impl Tool {
    /// Every tool, so a test can check the list.
    #[cfg(test)]
    pub const ALL: [Tool; 7] = [
        Tool::SystemdSysusers,
        Tool::Udevadm,
        Tool::Gpasswd,
        Tool::Getent,
        Tool::Systemctl,
        Tool::Busctl,
        Tool::Pacman,
    ];

    pub fn path(self) -> &'static str {
        match self {
            Tool::SystemdSysusers => "/usr/bin/systemd-sysusers",
            Tool::Udevadm => "/usr/bin/udevadm",
            Tool::Gpasswd => "/usr/bin/gpasswd",
            Tool::Getent => "/usr/bin/getent",
            Tool::Systemctl => "/usr/bin/systemctl",
            Tool::Busctl => "/usr/bin/busctl",
            Tool::Pacman => "/usr/bin/pacman",
        }
    }

    /// Runs the tool; a failure says the command and its status.
    pub fn run(self, args: &[&str]) -> Result<(), String> {
        let status = Command::new(self.path())
            .args(args)
            .status()
            .map_err(|e| format!("{}: {e}", self.path()))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("{} {}: {status}", self.path(), args.join(" ")))
        }
    }

    /// Whether the tool exits with status 0, its output unread: `systemctl is-active` and the
    /// like.
    pub fn succeeds(self, args: &[&str]) -> Result<bool, String> {
        Command::new(self.path())
            .args(args)
            .output()
            .map(|out| out.status.success())
            .map_err(|e| format!("{}: {e}", self.path()))
    }

    /// Runs the tool and returns its standard output, or `None` for exit status 2, `getent`'s
    /// "not found".
    pub fn output(self, args: &[&str]) -> Result<Option<String>, String> {
        let out = Command::new(self.path())
            .args(args)
            .output()
            .map_err(|e| format!("{}: {e}", self.path()))?;
        match out.status.code() {
            Some(0) => Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned())),
            Some(2) => Ok(None),
            _ => Err(format!(
                "{} {}: {}",
                self.path(),
                args.join(" "),
                out.status
            )),
        }
    }
}

/// The effective user ID: the second number of `/proc/self/status`'s `Uid:` line (real,
/// effective, saved, file system; proc(5)).
pub fn parse_effective_uid(status: &str) -> Option<u32> {
    status
        .lines()
        .find_map(|l| l.strip_prefix("Uid:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

/// The supplementary group IDs of `/proc/self/status`'s `Groups:` line: the groups this session
/// really has, which a new membership joins only at the next login.
pub fn parse_groups(status: &str) -> Vec<u32> {
    status
        .lines()
        .find_map(|l| l.strip_prefix("Groups:"))
        .map(|g| {
            g.split_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

pub fn process_status() -> Result<String, String> {
    fs::read_to_string("/proc/self/status").map_err(|e| format!("/proc/self/status: {e}"))
}

pub fn effective_uid() -> Result<u32, String> {
    parse_effective_uid(&process_status()?)
        .ok_or_else(|| "no Uid: line in /proc/self/status".into())
}

/// Whether the Arch package `opendeepcool` is installed: `pacman -Q` succeeds. The query needs no
/// root.
pub fn package_installed() -> Result<bool, String> {
    Tool::Pacman.succeeds(&["-Q", "opendeepcool"])
}

/// The name of a user ID, from `getent passwd`.
pub fn user_name(uid: u32) -> Result<String, String> {
    let line = Tool::Getent
        .output(&["passwd", &uid.to_string()])?
        .ok_or_else(|| format!("no user with ID {uid}"))?;
    line.split(':')
        .next()
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("getent passwd {uid}: {line:?}"))
}

/// The checkout this tool was built from.
pub fn repo_root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    here.canonicalize().unwrap_or(here)
}

/// A file the development setup installs, from the checkout.
pub struct Install {
    pub source: &'static str,
    pub target: &'static str,
}

/// The product's udev rule and sysusers file, and the dev-only reconnect rule (owner,
/// 2026-10-24).
pub const FILES: [Install; 3] = [
    Install {
        source: "packaging/sysusers/opendeepcool.conf",
        target: "/etc/sysusers.d/opendeepcool.conf",
    },
    Install {
        source: "packaging/udev/70-opendeepcool.rules",
        target: "/etc/udev/rules.d/70-opendeepcool.rules",
    },
    Install {
        source: "tools/dev/reconnect.rules",
        target: "/etc/udev/rules.d/71-opendeepcool-dev-reconnect.rules",
    },
];

/// The dev-only reconnect rule, the last of [`FILES`]: all `setup --test-access` installs.
pub const RECONNECT_RULE: &Install = &FILES[2];

/// The folders the dev copy needs, parents first; each one missing is created and recorded.
pub const DIRS: [&str; 13] = [
    "/usr/local/libexec",
    "/usr/local/libexec/opendeepcool-dev",
    "/etc/systemd/system/opendeepcool.service.d",
    "/etc/systemd/system/opendeepcool-gpu-rank.service.d",
    "/etc/dbus-1",
    "/etc/dbus-1/system.d",
    "/etc/polkit-1/actions",
    "/etc/systemd/user/opendeepcool-audio.service.d",
    "/usr/local/share/applications",
    "/usr/local/share/icons",
    "/usr/local/share/icons/hicolor",
    "/usr/local/share/icons/hicolor/scalable",
    "/usr/local/share/icons/hicolor/scalable/apps",
];

/// The dev copy of the display service, of the GPU rank helper, of the sound helper and of the
/// settings app, built `--release` by the user's side of `setup` (solution review P5-03); the
/// root step only copies them.
pub const BINARIES: [Install; 4] = [
    Install {
        source: "target/release/opendeepcoold",
        target: "/usr/local/libexec/opendeepcool-dev/opendeepcoold",
    },
    Install {
        source: "target/release/odc-gpu-rank",
        target: "/usr/local/libexec/opendeepcool-dev/odc-gpu-rank",
    },
    Install {
        source: "target/release/opendeepcool-audio",
        target: "/usr/local/libexec/opendeepcool-dev/opendeepcool-audio",
    },
    Install {
        source: "target/release/opendeepcool",
        target: "/usr/local/libexec/opendeepcool-dev/opendeepcool",
    },
];

/// The settings app's launcher entry, whose `Exec` names the dev copy's app, and its icon
/// (Phase 10 plan, Task 9), in `/usr/local/share`, which launchers read (`XDG_DATA_DIRS`).
pub const APP_FILES: [Install; 2] = [
    Install {
        source: "tools/dev/io.github.dtmarangoni.OpenDeepCool.desktop",
        target: "/usr/local/share/applications/io.github.dtmarangoni.OpenDeepCool.desktop",
    },
    Install {
        source: "packaging/icons/io.github.dtmarangoni.OpenDeepCool.svg",
        target: "/usr/local/share/icons/hicolor/scalable/apps/io.github.dtmarangoni.OpenDeepCool.svg",
    },
];

/// The dev copy's units and their drop-ins, the D-Bus policy and the polkit actions (Phase 7
/// plan, Task 8; owner, 2026-10-29), and the sound helper's user unit with its drop-in (Phase 9
/// plan, Task 4).
pub const SERVICE_FILES: [Install; 8] = [
    Install {
        source: "packaging/systemd/opendeepcool.service",
        target: "/etc/systemd/system/opendeepcool.service",
    },
    Install {
        source: "tools/dev/opendeepcool-dev.conf",
        target: "/etc/systemd/system/opendeepcool.service.d/dev.conf",
    },
    Install {
        source: "packaging/systemd/opendeepcool-gpu-rank.service",
        target: "/etc/systemd/system/opendeepcool-gpu-rank.service",
    },
    Install {
        source: "tools/dev/opendeepcool-gpu-rank-dev.conf",
        target: "/etc/systemd/system/opendeepcool-gpu-rank.service.d/dev.conf",
    },
    Install {
        source: "packaging/dbus/io.github.dtmarangoni.OpenDeepCool1.conf",
        target: "/etc/dbus-1/system.d/io.github.dtmarangoni.OpenDeepCool1.conf",
    },
    Install {
        source: "packaging/polkit/io.github.dtmarangoni.OpenDeepCool1.policy",
        target: "/etc/polkit-1/actions/io.github.dtmarangoni.OpenDeepCool1.policy",
    },
    Install {
        source: "packaging/systemd-user/opendeepcool-audio.service",
        target: "/etc/systemd/user/opendeepcool-audio.service",
    },
    Install {
        source: "tools/dev/opendeepcool-audio-dev.conf",
        target: "/etc/systemd/user/opendeepcool-audio.service.d/dev.conf",
    },
];

/// The display service's bus name, which `check` looks for.
pub const BUS_NAME: &str = "io.github.dtmarangoni.OpenDeepCool1";

/// The LP360's hidraw node, found by USB ID.
pub fn lp360_node() -> Result<Option<HidrawNode>, String> {
    HidrawConnector::system()
        .find()
        .map_err(|e| format!("{}: {}", e.path.display(), e.error))
}

/// Every hidraw node of the LP360, found as the udev rule finds the cooler: each hidraw device
/// under `<sys>/class/hidraw` whose own folder, or a parent's below `<sys>`, has both the
/// cooler's `idVendor` and `idProduct`, since the rule's `ATTRS` keys must all match on one
/// device (udev(7)). Each node is `<dev>/<its name>`, sorted. Never by a node's number.
pub fn lp360_nodes(sys: &Path, dev: &Path) -> Vec<PathBuf> {
    let (Ok(top), Ok(entries)) = (sys.canonicalize(), fs::read_dir(sys.join("class/hidraw")))
    else {
        return Vec::new();
    };
    let has = |dir: &Path, name: &str, id: &str| {
        fs::read_to_string(dir.join(name)).is_ok_and(|value| value.trim_end() == id)
    };
    let mut nodes: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| {
            entry.path().canonicalize().is_ok_and(|folder| {
                folder
                    .ancestors()
                    .take_while(|dir| dir.starts_with(&top) && *dir != top)
                    .any(|dir| {
                        has(dir, "idVendor", LP360_VENDOR) && has(dir, "idProduct", LP360_PRODUCT)
                    })
            })
        })
        .map(|entry| dev.join(entry.file_name()))
        .collect();
    nodes.sort();
    nodes
}

/// The LP360's USB device folder, found by `idVendor` and `idProduct`.
pub fn lp360_usb_device() -> Option<PathBuf> {
    usb_device(Path::new("/sys"), LP360_VENDOR, LP360_PRODUCT)
}

/// The CPU's RAPL package zones, found as the display service finds them.
pub fn package_zones() -> Vec<PathBuf> {
    odc_sensors::rapl_package_zones(Path::new("/sys"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_effective_uid_and_groups_come_from_proc_status() {
        let status = "Name:\tx\nUid:\t1000\t0\t0\t0\nGroups:\t956 998 1000 \n";
        assert_eq!(parse_effective_uid(status), Some(0));
        assert_eq!(parse_groups(status), [956, 998, 1000]);
        assert_eq!(parse_effective_uid("Name:\tx\n"), None);
    }

    #[test]
    fn the_dev_tool_may_start_only_these_system_tools() {
        assert_eq!(
            Tool::ALL.map(Tool::path),
            [
                "/usr/bin/systemd-sysusers",
                "/usr/bin/udevadm",
                "/usr/bin/gpasswd",
                "/usr/bin/getent",
                "/usr/bin/systemctl",
                "/usr/bin/busctl",
                "/usr/bin/pacman",
            ]
        );
    }

    // The dev copy's launcher entry is the product's, but for `Exec`, which names the dev
    // copy's app (Phase 10 plan, Task 9).
    #[test]
    fn the_dev_launcher_entry_is_the_product_s_but_for_exec() {
        let read = |path: &str| {
            std::fs::read_to_string(repo_root().join(path)).expect("the launcher entry")
        };
        let product = read("packaging/applications/io.github.dtmarangoni.OpenDeepCool.desktop");
        let dev = read(APP_FILES[0].source);
        assert!(product.lines().any(|l| l == "Exec=opendeepcool"));
        assert_eq!(
            dev,
            product.replace(
                "Exec=opendeepcool\n",
                &format!("Exec={}\n", BINARIES[3].target)
            )
        );
        assert!(BINARIES[3].target.ends_with("/opendeepcool"));
    }

    #[test]
    fn every_installed_file_and_folder_is_one_the_manifest_accepts() {
        for file in FILES.iter().chain(&SERVICE_FILES).chain(&APP_FILES) {
            assert!(
                odc_manifest::Entry::file(file.target).is_ok(),
                "{}",
                file.target
            );
            assert!(repo_root().join(file.source).is_file(), "{}", file.source);
        }
        for binary in &BINARIES {
            assert!(
                odc_manifest::Entry::file(binary.target).is_ok(),
                "{}",
                binary.target
            );
        }
        for dir in DIRS {
            assert!(odc_manifest::Entry::dir(dir).is_ok(), "{dir}");
        }
    }
}
