//! Fake sysfs, `/dev`, procfs and tool trees, for the tests and for the end-to-end program's fake
//! mode.
//! A regular file stands in for each device node. Every name and ID is made up, except the LP360's
//! public USB ID (AGENTS.md rule 10). The sensor fixtures built on it are in
//! [`crate::fixtures`].

use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Component, Path, PathBuf};

use crate::hardware::Roots;

/// The LP360's `HID_ID=` value, as the kernel writes it (`%04X:%08X:%08X`).
pub const LP360_HID_ID: &str = "0003:00003633:0000000C";

/// A fake `/sys` and `/dev` under one folder.
pub struct FakeTree {
    root: PathBuf,
}

impl FakeTree {
    /// An empty tree at `root`, replacing what was there.
    pub fn create(root: impl Into<PathBuf>) -> io::Result<FakeTree> {
        let root = root.into();
        match fs::remove_dir_all(&root) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        for dir in ["sys/class/hidraw", "sys/bus/usb/devices", "dev"] {
            fs::create_dir_all(root.join(dir))?;
        }
        Ok(FakeTree { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn roots(&self) -> Roots {
        Roots {
            sysfs: self.root.join("sys"),
            dev: self.root.join("dev"),
            proc: self.root.join("proc"),
            bin: self.root.join("bin"),
            run: self.root.join("run"),
        }
    }

    /// The full path of `path`, which must be relative and stay inside the tree: an absolute
    /// path would replace the root and reach the real system.
    fn inside(&self, path: &Path) -> io::Result<PathBuf> {
        if path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        {
            Ok(self.root.join(path))
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} isn't a relative path inside the tree", path.display()),
            ))
        }
    }

    /// A file at `path` with `contents`, its folders made as needed. Returns its full path.
    pub fn file(&self, path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<PathBuf> {
        let full = self.inside(path.as_ref())?;
        if let Some(dir) = full.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&full, contents)?;
        Ok(full)
    }

    /// A symbolic link at `path` to `target`, written as given, so a relative link resolves
    /// inside the tree as it does in sysfs. Returns the link's full path.
    pub fn symlink(&self, path: impl AsRef<Path>, target: impl AsRef<Path>) -> io::Result<PathBuf> {
        let full = self.inside(path.as_ref())?;
        if let Some(dir) = full.parent() {
            fs::create_dir_all(dir)?;
        }
        symlink(target, &full)?;
        Ok(full)
    }

    /// Sets the permission bits of `path`.
    pub fn mode(&self, path: impl AsRef<Path>, mode: u32) -> io::Result<()> {
        let full = self.inside(path.as_ref())?;
        fs::set_permissions(full, fs::Permissions::from_mode(mode))
    }

    /// Removes `path`: a file, a link (never what it points to), or a folder with everything in
    /// it.
    pub fn remove(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let full = self.inside(path.as_ref())?;
        if fs::symlink_metadata(&full)?.is_dir() {
            fs::remove_dir_all(full)
        } else {
            fs::remove_file(full)
        }
    }

    /// A hidraw node whose device's uevent says `hid_id`, and its stand-in device file, which it
    /// returns.
    pub fn hidraw(&self, number: u32, hid_id: &str) -> io::Result<PathBuf> {
        let device = self
            .root
            .join(format!("sys/class/hidraw/hidraw{number}/device"));
        fs::create_dir_all(&device)?;
        fs::write(
            device.join("uevent"),
            format!("DRIVER=hid-generic\nHID_ID={hid_id}\nHID_NAME=Made-up Device\n"),
        )?;
        let node = self.root.join(format!("dev/hidraw{number}"));
        fs::write(&node, b"")?;
        Ok(node)
    }

    /// A USB device folder with its IDs and its `authorized` switch, which it returns.
    pub fn usb_device(
        &self,
        name: &str,
        vendor: &str,
        product: &str,
        authorized: &str,
    ) -> io::Result<PathBuf> {
        let dir = self.root.join("sys/bus/usb/devices").join(name);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("idVendor"), format!("{vendor}\n"))?;
        fs::write(dir.join("idProduct"), format!("{product}\n"))?;
        fs::write(dir.join("authorized"), authorized)?;
        Ok(dir)
    }

    /// A USB HID device's hidraw node laid out as the kernel lays it out, for the lookups that
    /// walk up from the node as udev's `ATTRS` keys do: the USB device's folder
    /// `sys/devices/<usb>` with its `idVendor` and `idProduct` (four lowercase hex digits, as
    /// sysfs writes them), its interface 0, the HID device in it with its `uevent`, and the
    /// node's folder `hidraw/hidraw<number>` there, whose `device` links back to the HID device.
    /// The class entry `sys/class/hidraw/hidraw<number>` links to the node's folder, and the
    /// stand-in device file `dev/hidraw<number>` holds `contents`; it returns that file. `usb`
    /// is a made-up path such as `pci0000:00/0000:00:0a.0/usb1/1-6`, or `…/usb1/1-3/1-3.2` behind
    /// a hub, whose own IDs the caller writes with [`FakeTree::file`].
    pub fn usb_hid(
        &self,
        usb: &str,
        vendor: &str,
        product: &str,
        number: u32,
        contents: &str,
    ) -> io::Result<PathBuf> {
        let device = format!("devices/{usb}");
        self.file(format!("sys/{device}/idVendor"), format!("{vendor}\n"))?;
        self.file(format!("sys/{device}/idProduct"), format!("{product}\n"))?;
        let port = usb.rsplit('/').next().unwrap_or(usb);
        let (vendor, product) = (vendor.to_uppercase(), product.to_uppercase());
        let hid_name = format!("0003:{vendor}:{product}.{number:04X}");
        let hid = format!("{device}/{port}:1.0/{hid_name}");
        self.file(
            format!("sys/{hid}/uevent"),
            format!(
                "DRIVER=hid-generic\nHID_ID=0003:0000{vendor}:0000{product}\n\
                 HID_NAME=Made-up Device\n"
            ),
        )?;
        let node = format!("{hid}/hidraw/hidraw{number}");
        self.file(
            format!("sys/{node}/uevent"),
            format!("MAJOR=240\nMINOR={number}\nDEVNAME=hidraw{number}\n"),
        )?;
        self.symlink(format!("sys/{node}/device"), format!("../../../{hid_name}"))?;
        self.symlink(
            format!("sys/class/hidraw/hidraw{number}"),
            format!("../../{node}"),
        )?;
        self.file(format!("dev/hidraw{number}"), contents)
    }
}
