//! A private D-Bus daemon for the tests (Phase 7 plan, Task 7; owner, 2026-10-29), and the two
//! waits they need without an async library: `dbus-daemon` with its configuration in a test
//! directory, its socket in a short folder of its own, and a minimal policy that lets every
//! connection own any name and call any other,
//! with no eavesdropping, as on the system bus. Started without root; stopped when dropped, or
//! when the thread that started it ends, so a test that dies without dropping it, a crash
//! included, leaves no daemon behind (code review CRV-12). The same daemon, with the AT-SPI
//! registry on it, is the settings app's accessibility bus in its end-to-end run (Phase 10 plan,
//! Task 8).

use std::fs;
use std::future::{Future, poll_fn};
use std::io::{self, BufRead, BufReader};
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::path::PathBuf;
use std::pin::pin;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

/// The daemon's configuration (dbus-daemon(1), CONFIGURATION FILE): no service directories, so
/// nothing is started on demand; receiving allowed as the system bus allows it
/// (`/usr/share/dbus-1/system.conf`), with no `eavesdrop` rule.
const CONFIG: &str = r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:path=SOCKET</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*"/>
    <allow own="*"/>
    <allow receive_type="method_call"/>
    <allow receive_type="method_return"/>
    <allow receive_type="error"/>
    <allow receive_type="signal"/>
  </policy>
</busconfig>
"#;

/// The configuration with a service directory, so the bus lists the services in `SERVICES` by
/// name: the same, with a `<servicedir>` line.
fn config_with_services(services: &Path) -> String {
    CONFIG.replace(
        "<auth>EXTERNAL</auth>",
        &format!(
            "<auth>EXTERNAL</auth>\n  <servicedir>{}</servicedir>",
            services.display()
        ),
    )
}

/// The AT-SPI registry's installed service file, where at-spi2-core's own bus configuration
/// (`/usr/share/defaults/at-spi2/accessibility.conf`) finds it, and its name on the bus.
pub const REGISTRY_SERVICE: &str =
    "/usr/share/dbus-1/accessibility-services/org.a11y.atspi.Registry.service";
const REGISTRY: &str = "org.a11y.atspi.Registry";

/// How long the registry may take to own its name.
const REGISTRY_WAIT: Duration = Duration::from_secs(10);

pub struct PrivateBus {
    child: Child,
    address: String,
    /// The AT-SPI registry, on an accessibility bus.
    registry: Option<Child>,
    /// The socket's folder, removed with the bus.
    socket_dir: PathBuf,
}

/// The longest path a Unix socket may have, its terminating zero included (`sun_path`, unix(7)).
const SOCKET_PATH_MAX: usize = 108;

/// A fresh folder for a socket, `<temp dir>/odc-bus-<pid>-<n>`, 0700: a test folder under cargo's
/// target folder can be deeper than a socket's path may be long, as in makepkg's build folder
/// (Phase 11 plan, Task 4: "Socket name too long").
fn socket_dir() -> io::Result<PathBuf> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("odc-bus-{}-{n}", std::process::id()));
        match fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => return Ok(dir),
            // A killed test's, with the same process ID: removed, then tried again.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                fs::remove_dir_all(&dir)?;
            }
            Err(e) => return Err(e),
        }
    }
}

/// `dbus-daemon` through util-linux's `setpriv --pdeathsig KILL`, as the headless weston runs:
/// it gets SIGKILL when the thread that starts it ends (prctl(2), `PR_SET_PDEATHSIG`), so a
/// test program that dies without dropping its bus doesn't leave the daemon running (code review
/// CRV-12). A bus is started on the thread that keeps it.
fn daemon() -> Command {
    let mut daemon = Command::new("setpriv");
    daemon.args(["--pdeathsig", "KILL", "--", "dbus-daemon"]);
    daemon
}

impl PrivateBus {
    /// Starts a daemon whose configuration lives in `dir`, with its socket in a short folder of
    /// its own, removed with the bus; returns once it listens. The daemon ends with the thread
    /// that starts it.
    ///
    /// # Errors
    ///
    /// When `setpriv` or `dbus-daemon` can't start, or the daemon prints no address.
    pub fn start(dir: &Path) -> io::Result<PrivateBus> {
        PrivateBus::start_with(dir, daemon())
    }

    /// An accessibility bus for the settings app's end-to-end run (Phase 10 plan, Task 8), which
    /// GTK reaches through `AT_SPI_BUS_ADDRESS`: the same daemon, with the AT-SPI registry
    /// started on it, the program the installed service file names; returns once the registry
    /// owns its name. Both run through util-linux's `setpriv --pdeathsig KILL`, so they end with
    /// the thread that started them, as the headless weston does; with an environment of their
    /// own (`PATH`, `runtime` as `XDG_RUNTIME_DIR`, GLib's in-memory settings, no session bus),
    /// so nothing reaches the user's session. The registry's log goes to `dir/registry.log`.
    ///
    /// Not at-spi2-core's own launcher: it starts the bus through dbus-broker where that's
    /// installed, which starts the registry only through systemd ("unit failed" in a private
    /// session). Not the registry started on demand either: it outlives its bus (both seen on
    /// the development PC, 2026-11-07). And not its service file's `--use-gnome-session`: there's
    /// no session manager to register with.
    ///
    /// # Errors
    ///
    /// When the registry's service file is missing or names no program (at-spi2-core isn't
    /// installed), when the registry doesn't own its name within 10 s, or as
    /// [`PrivateBus::start`].
    pub fn accessibility(dir: &Path, runtime: &Path) -> io::Result<PrivateBus> {
        let program = registry_program()?;
        let own = |command: &mut Command| {
            command
                .env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("XDG_RUNTIME_DIR", runtime)
                .env("GSETTINGS_BACKEND", "memory");
        };
        let mut daemon = daemon();
        own(&mut daemon);
        let mut bus = PrivateBus::start_with(dir, daemon)?;
        let mut registry = Command::new("setpriv");
        registry.args(["--pdeathsig", "KILL", "--"]).arg(&program);
        own(&mut registry);
        bus.registry = Some(
            registry
                .env("AT_SPI_BUS_ADDRESS", &bus.address)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(fs::File::create(dir.join("registry.log"))?)
                .spawn()?,
        );
        let started = Instant::now();
        while !owned(&bus.address, REGISTRY) {
            if started.elapsed() > REGISTRY_WAIT {
                return Err(io::Error::other(format!(
                    "the AT-SPI registry didn't own {REGISTRY} within {REGISTRY_WAIT:?}; its log: {}",
                    dir.join("registry.log").display()
                )));
            }
            thread::sleep(Duration::from_millis(10));
        }
        Ok(bus)
    }

    /// A bus on which the XDG desktop portal's name is **activatable**, as GDK needs it to read
    /// the system's dark or light preference (Phase 11a Task 1): a service directory in `dir`
    /// holds a file for `org.freedesktop.portal.Desktop` whose `Exec` is `/bin/true`. The
    /// portal itself is [`crate::portal::FakePortal`], started on this bus before GTK.
    ///
    /// # Errors
    ///
    /// As [`PrivateBus::start`], or when the service file can't be written.
    pub fn start_with_portal(dir: &Path) -> io::Result<PrivateBus> {
        let services = dir.join("services");
        fs::create_dir_all(&services)?;
        fs::write(
            services.join("org.freedesktop.portal.Desktop.service"),
            "[D-BUS Service]\nName=org.freedesktop.portal.Desktop\nExec=/bin/true\n",
        )?;
        PrivateBus::start_configured(dir, daemon(), Some(&services))
    }

    fn start_with(dir: &Path, daemon: Command) -> io::Result<PrivateBus> {
        PrivateBus::start_configured(dir, daemon, None)
    }

    fn start_configured(
        dir: &Path,
        mut daemon: Command,
        services: Option<&Path>,
    ) -> io::Result<PrivateBus> {
        fs::create_dir_all(dir)?;
        let socket_dir = socket_dir()?;
        let socket = socket_dir.join("bus");
        if socket.as_os_str().len() >= SOCKET_PATH_MAX {
            let _ = fs::remove_dir_all(&socket_dir);
            return Err(io::Error::other(format!(
                "{}: longer than a socket's path may be; set TMPDIR to a shorter folder",
                socket.display()
            )));
        }
        let config = dir.join("bus.conf");
        let text = match services {
            Some(services) => config_with_services(services),
            None => CONFIG.to_owned(),
        };
        fs::write(
            &config,
            text.replace("SOCKET", &socket.display().to_string()),
        )?;
        let mut child = daemon
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--nopidfile", "--nosyslog", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()?;
        let mut address = String::new();
        let stdout = child.stdout.take().expect("a piped stdout");
        BufReader::new(stdout).read_line(&mut address)?;
        let address = address.trim().to_owned();
        if address.is_empty() {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_dir_all(&socket_dir);
            return Err(io::Error::other("dbus-daemon printed no address"));
        }
        Ok(PrivateBus {
            child,
            address,
            registry: None,
            socket_dir,
        })
    }

    /// The daemon's address, for a connection to it.
    pub fn address(&self) -> &str {
        &self.address
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        for child in self.registry.iter_mut().chain([&mut self.child]) {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.socket_dir);
    }
}

/// The program the registry's installed service file starts: its `Exec=` line's first word.
fn registry_program() -> io::Result<String> {
    let text = fs::read_to_string(REGISTRY_SERVICE).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("{REGISTRY_SERVICE}: {e}; install at-spi2-core"),
        )
    })?;
    text.lines()
        .find_map(|line| line.strip_prefix("Exec="))
        .and_then(|exec| exec.split_whitespace().next())
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other(format!("{REGISTRY_SERVICE} names no program")))
}

/// Whether `name` has an owner on the bus at `address`.
fn owned(address: &str, name: &str) -> bool {
    zbus::block_on(async {
        let conn = zbus::connection::Builder::address(address).build().await?;
        let dbus = zbus::fdo::DBusProxy::new(&conn).await?;
        let name = zbus::names::BusName::try_from(name)?;
        dbus.name_has_owner(name).await
    })
    .unwrap_or(false)
}

/// Waits `duration`: a thread of its own wakes the task.
pub fn sleep(duration: Duration) -> impl Future<Output = ()> {
    let state = Arc::new(Mutex::new((false, None::<Waker>)));
    let timer = Arc::clone(&state);
    thread::spawn(move || {
        thread::sleep(duration);
        let mut state = timer.lock().expect("the timer");
        state.0 = true;
        if let Some(waker) = state.1.take() {
            waker.wake();
        }
    });
    poll_fn(move |cx| {
        let mut state = state.lock().expect("the timer");
        if state.0 {
            return Poll::Ready(());
        }
        state.1 = Some(cx.waker().clone());
        Poll::Pending
    })
}

/// `future`'s output, or `None` when `duration` passes first.
pub async fn within<F: Future>(duration: Duration, future: F) -> Option<F::Output> {
    let mut future = pin!(future);
    let mut timer = pin!(sleep(duration));
    poll_fn(|cx| {
        if let Poll::Ready(output) = future.as_mut().poll(cx) {
            return Poll::Ready(Some(output));
        }
        if timer.as_mut().poll(cx).is_ready() {
            return Poll::Ready(None);
        }
        Poll::Pending
    })
    .await
}
