//! `sysfs::usb_device` against a fake tree: the LP360 is found by its IDs among other devices,
//! in any letter case, and an interface or another product of the same vendor isn't it. And the
//! fake tree's USB HID node, laid out as the kernel lays it out.

use std::fs;
use std::path::PathBuf;

use odc_device::HidrawConnector;
use odc_testkit::fake_tree::FakeTree;
use odc_testkit::sysfs::{LP360_PRODUCT, LP360_VENDOR, usb_device};

#[test]
fn the_lp360_is_found_by_its_ids_among_other_devices() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sysfs-usb");
    let _ = fs::remove_dir_all(&root);
    let devices = root.join("bus/usb/devices");
    let device = |name: &str, ids: Option<(&str, &str)>| {
        let dir = devices.join(name);
        fs::create_dir_all(&dir).expect("a fake device folder");
        if let Some((vendor, product)) = ids {
            fs::write(dir.join("idVendor"), format!("{vendor}\n")).expect("idVendor");
            fs::write(dir.join("idProduct"), format!("{product}\n")).expect("idProduct");
        }
    };
    assert_eq!(usb_device(&root, LP360_VENDOR, LP360_PRODUCT), None);
    device("usb1", Some(("1d6b", "0002")));
    device("1-2", Some(("3633", "000d")));
    device("1-6:1.0", None);
    assert_eq!(usb_device(&root, LP360_VENDOR, LP360_PRODUCT), None);
    device("1-6", Some(("3633", "000C")));
    assert_eq!(
        usb_device(&root, LP360_VENDOR, LP360_PRODUCT),
        Some(devices.join("1-6"))
    );
}

/// `FakeTree::usb_hid` lays a node out as the kernel does: its class entry leads to the node's
/// folder in the HID device under the USB device's interface 0, so the USB device's IDs are on a
/// parent folder of the node's; the node's `device` is the HID device, by whose uevent the device
/// crate finds the cooler.
#[test]
fn a_usb_hid_node_is_laid_out_as_the_kernel_lays_it_out() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sysfs-usb-hid");
    let tree = FakeTree::create(&root).expect("a fake tree");
    let usb = "pci0000:00/0000:00:0a.0/usb1/1-6";
    let file = tree
        .usb_hid(usb, LP360_VENDOR, LP360_PRODUCT, 7, "contents")
        .expect("a hidraw node");
    assert_eq!(file, root.join("dev/hidraw7"));
    assert_eq!(
        fs::read_to_string(&file).expect("the device file"),
        "contents"
    );
    let real = root.canonicalize().expect("the tree");
    let device = real.join("sys/devices").join(usb);
    let node = root
        .join("sys/class/hidraw/hidraw7")
        .canonicalize()
        .expect("the class entry's target");
    assert_eq!(
        node,
        device.join("1-6:1.0/0003:3633:000C.0007/hidraw/hidraw7")
    );
    assert_eq!(
        fs::read_to_string(node.join("uevent")).expect("the node's uevent"),
        "MAJOR=240\nMINOR=7\nDEVNAME=hidraw7\n"
    );
    assert_eq!(
        node.join("device")
            .canonicalize()
            .expect("the node's device"),
        device.join("1-6:1.0/0003:3633:000C.0007")
    );
    for (name, id) in [("idVendor", LP360_VENDOR), ("idProduct", LP360_PRODUCT)] {
        assert_eq!(
            fs::read_to_string(device.join(name)).expect("an ID"),
            format!("{id}\n")
        );
    }
    let found = HidrawConnector::new(root.join("sys"), root.join("dev"))
        .find()
        .expect("a scan")
        .expect("the cooler");
    assert_eq!((found.name.as_str(), found.dev), ("hidraw7", file));
}

// The fixtures' IDs, as sysfs writes them, are the ones the device crate matches.
#[test]
fn the_fixtures_ids_are_the_devices() {
    assert_eq!(LP360_VENDOR, format!("{:04x}", odc_device::LP360_VENDOR));
    assert_eq!(LP360_PRODUCT, format!("{:04x}", odc_device::LP360_PRODUCT));
}
