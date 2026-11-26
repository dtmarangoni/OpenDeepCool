//! The `sd_notify` protocol (sd_notify(3)): one datagram to the socket systemd names in
//! `$NOTIFY_SOCKET`, a path or a name in the abstract namespace. The tests give the socket
//! themselves, since a test can't set the environment without `unsafe` (Rust 2024), which the
//! workspace forbids; and a `READY=1` that can't be sent leaves a journal line (architecture
//! review ARC-11).

use std::ffi::OsStr;
use std::fs::{self, DirBuilder};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::path::{Path, PathBuf};
use std::time::Duration;

use odc_service::log::{Priority, Recorded};
use odc_service::runtime::{notify_ready, sd_notify_to};

/// A short folder of the test's own, 0700: a socket's path may be at most 107 bytes (unix(7)),
/// which a folder under cargo's target folder can exceed, as in makepkg's build folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("odc-notify-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .expect("a scratch folder");
    dir
}

/// The one datagram `socket` got, within a second.
fn received(socket: &UnixDatagram) -> String {
    socket
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("a timeout");
    let mut buf = [0u8; 64];
    let n = socket.recv(&mut buf).expect("a datagram");
    String::from_utf8(buf[..n].to_vec()).expect("text")
}

#[test]
fn a_message_reaches_the_socket_systemd_names_by_its_path_even_one_not_in_utf8() {
    let dir = scratch("path");
    // File names are bytes: systemd's own sd_notify takes the path as it is.
    for name in [&b"notify.sock"[..], b"n\xff.sock"] {
        let path = dir.join(OsStr::from_bytes(name));
        let socket = UnixDatagram::bind(&path).expect("a socket to listen on");
        sd_notify_to(path.as_os_str(), "READY=1").expect("sent");
        assert_eq!(received(&socket), "READY=1", "{}", path.display());
    }
    fs::remove_dir_all(&dir).expect("cleaned");
}

#[test]
fn a_name_starting_with_at_is_in_the_abstract_namespace() {
    let name = format!("odc-notify-test-{}", std::process::id());
    let address = SocketAddr::from_abstract_name(name.as_bytes()).expect("an abstract name");
    let socket = UnixDatagram::bind_addr(&address).expect("a socket to listen on");
    sd_notify_to(OsStr::new(&format!("@{name}")), "WATCHDOG=1").expect("sent");
    assert_eq!(received(&socket), "WATCHDOG=1");
}

#[test]
fn a_ready_that_no_one_reads_is_an_error_line_in_the_journal() {
    let dir = scratch("gone");
    let gone: &Path = &dir.join("notify.sock");
    assert!(sd_notify_to(gone.as_os_str(), "READY=1").is_err());
    let journal = Recorded::default();
    notify_ready(Some(gone.as_os_str()), &journal);
    let lines = journal.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].0, Priority::Error);
    assert!(
        lines[0]
            .1
            .starts_with("systemd can't be told the service is ready"),
        "{lines:?}"
    );
    // Sent, it says nothing; and outside systemd there's no one to tell.
    let socket = UnixDatagram::bind(gone).expect("a socket to listen on");
    let quiet = Recorded::default();
    notify_ready(Some(gone.as_os_str()), &quiet);
    notify_ready(None, &quiet);
    assert_eq!(received(&socket), "READY=1");
    assert!(quiet.lines().is_empty(), "{:?}", quiet.lines());
    fs::remove_dir_all(&dir).expect("cleaned");
}
