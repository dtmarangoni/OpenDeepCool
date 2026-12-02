//! A private bus ends with the thread that started it (code review CRV-12): a test program that
//! dies, a crash included, never drops its buses, and a daemon that outlived it kept running
//! until someone stopped it. The bus is started on a thread that then ends, as the test
//! program's would, and must stop answering.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use odc_testkit::bus::PrivateBus;
use zbus::connection;

/// How long a daemon may take to end once its thread has: it gets SIGKILL as the thread ends.
const ENDS_WITHIN: Duration = Duration::from_secs(5);

/// How a bus starts: [`PrivateBus::start`] or [`PrivateBus::start_with_portal`].
type Start = fn(&Path) -> std::io::Result<PrivateBus>;

/// A connection to `bus` succeeds.
fn answers(bus: &PrivateBus) -> bool {
    zbus::block_on(connection::Builder::address(bus.address()).build()).is_ok()
}

#[test]
fn a_bus_ends_with_the_thread_that_started_it() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bus-ends");
    let _ = fs::remove_dir_all(&dir);
    let starts: [(&str, Start); 2] = [
        ("plain", PrivateBus::start),
        ("portal", PrivateBus::start_with_portal),
    ];
    for (name, start) in starts {
        let at = dir.join(name);
        let bus = thread::spawn(move || {
            let bus = start(&at).expect("a bus");
            assert!(
                answers(&bus),
                "the {name} bus answers while its thread lives"
            );
            bus
        })
        .join()
        .expect("the thread that starts the bus");
        let ended = Instant::now();
        while answers(&bus) {
            assert!(
                ended.elapsed() < ENDS_WITHIN,
                "the {name} bus still answers {ENDS_WITHIN:?} after the thread that started it ended"
            );
            thread::sleep(Duration::from_millis(10));
        }
        eprintln!(
            "the {name} bus ended {:?} after its thread",
            ended.elapsed()
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
