//! The Omarchy theme for the window (Phase 10 plan, Task 7; `docs/design/settings-app.md`,
//! Theme): the current Omarchy theme, read from `<state>/current/theme`, where `<state>` is
//! `~/.local/state/omarchy` or `--omarchy-state`, and followed live. Whether to show it is the
//! window's to decide (Phase 11a Task 11: with the service's two theme settings and the system's
//! preference); this module only tells it what Omarchy has, or that it has nothing.
//!
//! While the window follows the system's theme, the user's own `shell.toml` is read too, from
//! `<config>`, which is `~/.config/omarchy` or `--omarchy-config`, and merged over the theme's,
//! as Omarchy's shell merges them (the design's D78, after the owner's answer of 2026-12-15); its
//! folder is watched only then. Each file is read by the design's D79 ([`read`], 2026-12-15):
//! opened without blocking, so a FIFO in its place never freezes the window; refused unless it is
//! a plain file of 1 MiB at most in UTF-8, each refusal named in the journal.
//!
//! Omarchy switches theme by staging it in `current/next-theme`, removing `current/theme` and
//! moving the staged folder in its place (its `omarchy-theme-set`, read 2026-11-06), so a
//! `GFileMonitor` on `current/` sees every switch, and one on `current/theme/` an edit in place.
//! Each folder of that path is watched once it exists, and the nearest existing one above it
//! meanwhile, so a theme that appears later is found too (decisions log D65); so is `<config>`,
//! and the folder of the file a linked user's `shell.toml` names. After 150 ms of quiet the files
//! are read again, and the window takes the theme only when its tokens changed: the same provider
//! reloaded, the preview and the tiles redrawn, the page and scroll position kept.

use std::cell::{Cell, RefCell};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};

use super::window::{WeakWindow, Window};
use crate::theme::{self, Contents, Theme, Tokens};
use crate::window_style;

/// The quiet a change waits for before the theme is read again.
pub const QUIET: Duration = Duration::from_millis(150);

/// The current theme's folder in an Omarchy state folder.
pub fn theme_dir(state: &Path) -> PathBuf {
    state.join("current").join("theme")
}

/// The most a theme's file may hold (design, D79): 1 MiB.
const MOST: u64 = 1_048_576;

/// Reads the file at `path` by the design's D79: opened read-only and without blocking, so a FIFO
/// in its place never freezes the window, a link followed; refused unread when the opened file
/// isn't a plain file or holds more than 1 MiB, and refused when more came, when it isn't UTF-8
/// or on any other error of the system's; missing only when it doesn't exist, a link that names
/// nothing included.
pub fn read(path: &Path) -> Contents {
    match opened(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Contents::Missing,
        Err(error) => Contents::Refused(theme::one_line(&error.to_string())),
    }
}

fn opened(path: &Path) -> io::Result<Contents> {
    use rustix::fs::{Mode, OFlags};
    // `O_NONBLOCK` has no effect on a regular file (open(2)); a FIFO opens at once (fifo(7)) and
    // is refused below, unread.
    let file = fs::File::from(rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    // The opened file's own metadata, never the path's again.
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Ok(Contents::Refused("not a plain file".to_owned()));
    }
    if metadata.len() > MOST {
        return Ok(too_big());
    }
    bounded(file)
}

/// At most 1 MiB and one byte of `file`: refused when more came, as from a file that grew, or
/// when it isn't UTF-8.
fn bounded(file: impl Read) -> io::Result<Contents> {
    let mut bytes = Vec::new();
    file.take(MOST + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_or(true, |read| read > MOST) {
        return Ok(too_big());
    }
    Ok(String::from_utf8(bytes).map_or_else(
        |_| Contents::Refused("not UTF-8".to_owned()),
        Contents::Text,
    ))
}

fn too_big() -> Contents {
    Contents::Refused(format!("more than {MOST} bytes"))
}

/// The user's own `shell.toml` in its folder (design, D78).
fn user_shell(config: &Path) -> PathBuf {
    config.join("shell.toml")
}

/// Reads the Omarchy theme in `state`: `None` when there is none, a `colors.toml` that is missing,
/// can't be read (D79) or isn't TOML counting as none (the design's rule for "found"); each
/// problem goes to `log`, one line each. `config`, the user's folder, is given only while the
/// window follows the system's theme: its `shell.toml` is then read too, once the theme is found,
/// and merged over the theme's (D78); without it, that file is never opened.
pub fn load(state: Option<&Path>, config: Option<&Path>, log: &dyn Fn(&str)) -> Option<Theme> {
    let state = state?;
    let dir = theme_dir(state);
    let colors = match read(&dir.join("colors.toml")) {
        Contents::Text(text) => text,
        Contents::Missing => return None,
        Contents::Refused(why) => {
            log(&format!(
                "theme: colors.toml: can't be read ({why}); there is no Omarchy theme"
            ));
            return None;
        }
    };
    if let Err(error) = colors.parse::<toml::Table>() {
        log(&format!(
            "theme: colors.toml: not TOML ({}); there is no Omarchy theme",
            error.to_string().lines().next().unwrap_or_default()
        ));
        return None;
    }
    let shell = read(&dir.join("shell.toml"));
    let user = config.map_or(Contents::Missing, |config| read(&user_shell(config)));
    let mut theme = theme::theme_of(Some(&colors), &shell, &user);
    // The window follows Omarchy's own Window Opacity, from its toggle files (Task 45).
    theme.tokens.opacity = window_style::omarchy_opacity(state);
    for problem in &theme.problems {
        log(&format!("theme: {problem}"));
    }
    Some(theme)
}

fn source(theme_found: bool) -> &'static str {
    if theme_found {
        "the Omarchy theme"
    } else {
        "no Omarchy theme"
    }
}

/// The folders watched for `state`: each of `state`, `current/`, `current/theme/`, `toggles/` and
/// `toggles/hypr/` (Omarchy's Window Opacity, Task 45) that exists, and the nearest existing
/// folder above `state` when it doesn't. With `config`, given while the window follows the
/// system's theme (design, D78): that folder too, or the nearest existing one above it while it is
/// missing, and, when its `shell.toml` is a link, the folder of each file the link names. Each
/// folder once.
fn watched(state: &Path, config: Option<&Path>) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = [
        state.to_path_buf(),
        state.join("current"),
        theme_dir(state),
        state.join("toggles"),
        window_style::toggles_dir(state),
    ]
    .into_iter()
    .filter(|p| p.is_dir())
    .collect();
    if folders.is_empty() {
        folders.extend(nearest(state));
    }
    if let Some(config) = config {
        let more = nearest(config)
            .into_iter()
            .chain(link_folders(&user_shell(config)));
        for folder in more {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }
    folders
}

/// `path` when it is a folder, else the nearest folder above it.
fn nearest(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .find(|folder| folder.is_dir())
        .map(Path::to_path_buf)
}

/// The most links followed from the user's `shell.toml`: as many as the kernel follows in one
/// path (path_resolution(7), `ELOOP`).
const MAX_LINKS: usize = 40;

/// When `file` is a link, the folder of each file its chain of links names, or the nearest one
/// above it while it is missing: an edit of the file a link names happens there (design, D78).
/// Each folder as the system resolves it, its `..` and links followed, as the link's own are.
fn link_folders(file: &Path) -> Vec<PathBuf> {
    let mut folders = Vec::new();
    let mut at = file.to_path_buf();
    for _ in 0..MAX_LINKS {
        let Ok(target) = fs::read_link(&at) else {
            break;
        };
        // A relative target is read from the link's own folder; an absolute one stands alone.
        let target = match at.parent() {
            Some(folder) => folder.join(target),
            None => target,
        };
        if let Some(folder) = target.parent().and_then(nearest) {
            let folder = fs::canonicalize(&folder).unwrap_or(folder);
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        at = target;
    }
    folders
}

struct Inner {
    window: WeakWindow,
    state: PathBuf,
    /// The user's folder, `~/.config/omarchy` or `--omarchy-config` (design, D78).
    config: Option<PathBuf>,
    /// Whether the window follows the system's theme: true at the start, as the settings' defaults
    /// are, and then as the window says. Only then is the user's file read and its folder watched.
    followed: Cell<bool>,
    log: Box<dyn Fn(&str)>,
    /// The Omarchy theme the window was given last.
    tokens: RefCell<Option<Tokens>>,
    monitors: RefCell<Vec<gio::FileMonitor>>,
    timer: RefCell<Option<glib::SourceId>>,
}

/// Follows the Omarchy theme for a window; it follows as long as it's kept.
#[derive(Clone)]
pub struct LiveTheme(Rc<Inner>);

impl LiveTheme {
    /// The Omarchy theme in `state` for a window about to be built, if there is one, with the
    /// source logged. The window's settings follow the system's theme until the service says
    /// otherwise, so the user's `shell.toml` in `config` is read too (design, D78).
    pub fn first(state: Option<&Path>, config: Option<&Path>, log: &dyn Fn(&str)) -> Option<Theme> {
        let theme = load(state, config, log);
        log(&format!("theme: {}", source(theme.is_some())));
        theme
    }

    /// Follows `state`, and the user's folder `config`, for `window`, which was given `tokens`
    /// (`None`: no Omarchy theme) now, and tells the window to say whether it follows the
    /// system's theme ([`Window::on_follow_system`]). Without a state folder, as away from
    /// Omarchy with no home folder, there's nothing to follow.
    pub fn follow(
        window: &Window,
        state: Option<PathBuf>,
        config: Option<PathBuf>,
        tokens: Option<Tokens>,
        log: impl Fn(&str) + 'static,
    ) -> Option<LiveTheme> {
        let live = LiveTheme(Rc::new(Inner {
            window: window.downgrade(),
            state: state?,
            config,
            followed: Cell::new(true),
            log: Box::new(log),
            tokens: RefCell::new(tokens),
            monitors: RefCell::new(Vec::new()),
            timer: RefCell::new(None),
        }));
        live.watch();
        let weak = Rc::downgrade(&live.0);
        window.on_follow_system(move |on| {
            weak.upgrade()
                .and_then(|inner| LiveTheme(inner).set_followed(on))
        });
        Some(live)
    }

    /// The user's folder while the window follows the system's theme.
    fn config(&self) -> Option<&Path> {
        self.0.config.as_deref().filter(|_| self.0.followed.get())
    }

    /// The window follows the system's theme now, or no longer (design, D78). Turned on, the
    /// theme is read at once, the user's `shell.toml` included, and given back when it changed,
    /// for the window to take before it resolves its theme, so no frame shows the theme without
    /// the user's keys; turned off, the user's folder is no longer watched, and the later reads
    /// leave the file alone. `None` when the window has nothing to take.
    pub fn set_followed(&self, on: bool) -> Option<Option<Tokens>> {
        if self.0.followed.replace(on) == on {
            return None;
        }
        self.watch();
        if !on {
            return None;
        }
        let tokens = self.read_now();
        if tokens == *self.0.tokens.borrow() {
            return None;
        }
        *self.0.tokens.borrow_mut() = tokens;
        (self.0.log)(&format!("theme: reloaded, {}", source(tokens.is_some())));
        Some(tokens)
    }

    /// The theme's tokens as the files give them now.
    fn read_now(&self) -> Option<Tokens> {
        load(Some(&self.0.state), self.config(), &*self.0.log).map(|theme| theme.tokens)
    }

    /// Watches the folders of the path, again, as they are now.
    fn watch(&self) {
        let mut monitors = Vec::new();
        for folder in watched(&self.0.state, self.config()) {
            match gio::File::for_path(&folder).monitor_directory(
                gio::FileMonitorFlags::WATCH_MOVES,
                None::<&gio::Cancellable>,
            ) {
                Ok(monitor) => {
                    let weak = Rc::downgrade(&self.0);
                    monitor.connect_changed(move |_, _, _, _| {
                        if let Some(inner) = weak.upgrade() {
                            LiveTheme(inner).changed();
                        }
                    });
                    monitors.push(monitor);
                }
                Err(error) => {
                    (self.0.log)(&format!(
                        "theme: {} can't be watched: {error}",
                        folder.display()
                    ));
                }
            }
        }
        // The old monitors stop when dropped.
        *self.0.monitors.borrow_mut() = monitors;
    }

    /// A change: the theme is read again after 150 ms of quiet.
    fn changed(&self) {
        if let Some(timer) = self.0.timer.borrow_mut().take() {
            timer.remove();
        }
        let weak = Rc::downgrade(&self.0);
        let timer = glib::timeout_add_local_once(QUIET, move || {
            if let Some(inner) = weak.upgrade() {
                inner.timer.borrow_mut().take();
                LiveTheme(inner).reload();
            }
        });
        *self.0.timer.borrow_mut() = Some(timer);
    }

    fn reload(&self) {
        self.watch();
        let Some(window) = self.0.window.upgrade() else {
            return;
        };
        let tokens = self.read_now();
        if tokens == *self.0.tokens.borrow() {
            return;
        }
        window.omarchy_theme(tokens);
        *self.0.tokens.borrow_mut() = tokens;
        (self.0.log)(&format!("theme: reloaded, {}", source(tokens.is_some())));
    }

    /// The Omarchy theme the window was given last, for the tests.
    pub fn tokens(&self) -> Option<Tokens> {
        *self.0.tokens.borrow()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_watched_folders_follow_what_exists() {
        let root = std::env::temp_dir().join(format!("odc-app-watched-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("a folder");
        let state = root.join("omarchy");
        // Nothing of the state yet: the nearest folder above it.
        assert_eq!(watched(&state, None), std::slice::from_ref(&root));
        fs::create_dir_all(state.join("current")).expect("current");
        assert_eq!(
            watched(&state, None),
            [state.clone(), state.join("current")]
        );
        fs::create_dir_all(theme_dir(&state)).expect("theme");
        assert_eq!(
            watched(&state, None),
            [state.clone(), state.join("current"), theme_dir(&state)]
        );
        // Omarchy's toggle files too, once their folders exist.
        fs::create_dir_all(window_style::toggles_dir(&state)).expect("toggles");
        assert_eq!(
            watched(&state, None),
            [
                state.clone(),
                state.join("current"),
                theme_dir(&state),
                state.join("toggles"),
                window_style::toggles_dir(&state)
            ]
        );
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // The Omarchy theme's tokens carry Omarchy's own Window Opacity, read from its toggle files at
    // each load (Phase 11a Task 45), and its corners are untouched.
    #[test]
    fn the_omarchy_theme_carries_omarchy_s_window_opacity() {
        use odc_ipc::WindowOpacity;
        let root = std::env::temp_dir().join(format!("odc-app-opacity-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(theme_dir(&root)).expect("a theme folder");
        fs::write(
            theme_dir(&root).join("colors.toml"),
            "mode = \"dark\"\nbackground = \"#1f2120\"\nforeground = \"#e4dccb\"\naccent = \"#d9a35b\"\n",
        )
        .expect("colors");
        let opacity = || load(Some(&root), None, &|_| {}).expect("a theme").tokens;
        // No toggle file: transparent, Omarchy's default; the corners are not the app's.
        let tokens = opacity();
        assert_eq!(tokens.opacity, WindowOpacity::Transparent);
        assert_eq!(tokens.corners, None);
        let toggles = window_style::toggles_dir(&root);
        fs::create_dir_all(&toggles).expect("toggles");
        fs::write(toggles.join("window-glassy.lua"), "-- glassy\n").expect("glassy");
        assert_eq!(opacity().opacity, WindowOpacity::Glassy);
        fs::write(toggles.join("window-opaque.lua"), "-- opaque\n").expect("opaque");
        assert_eq!(opacity().opacity, WindowOpacity::Opaque);
        fs::remove_file(toggles.join("window-opaque.lua")).expect("removed");
        fs::remove_file(toggles.join("window-glassy.lua")).expect("removed");
        assert_eq!(opacity().opacity, WindowOpacity::Transparent);
        // Without a state folder there is no theme, and so no mode to follow.
        assert!(load(None, None, &|_| {}).is_none());
        fs::remove_dir_all(&root).expect("cleaned");
    }

    /// A made-up `colors.toml` with every key the app reads (rule 10).
    const COLORS: &str = r##"mode = "dark"
accent = "#d9a35b"
selection = "#4a4235"
muted = "#9c9585"
background = "#1f2120"
lighter_background = "#2a2c2a"
foreground = "#e4dccb"
red = "#e07a6e"
yellow = "#d9b45b"
green = "#98bf7c"
"##;

    /// An empty made-up state folder with its theme folder, for one test.
    fn fresh(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("odc-app-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(theme_dir(&root)).expect("a theme folder");
        root
    }

    /// `read` on a thread of its own, so a read that blocks fails the test instead of hanging it:
    /// what it gives, and the lines it logged.
    fn returns<T: Send + 'static>(
        read: impl FnOnce(&dyn Fn(&str)) -> T + Send + 'static,
    ) -> (T, Vec<String>) {
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let lines = RefCell::new(Vec::new());
            let got = read(&|line| lines.borrow_mut().push(line.to_owned()));
            let _ = send.send((got, lines.into_inner()));
        });
        receive
            .recv_timeout(Duration::from_secs(10))
            .expect("the read returned within 10 s")
    }

    /// [`load`] of `state`, with the user's folder `config`, through [`returns`].
    fn load_returns(state: &Path, config: Option<&Path>) -> (Option<Theme>, Vec<String>) {
        let (state, config) = (state.to_path_buf(), config.map(Path::to_path_buf));
        returns(move |log| load(Some(&state), config.as_deref(), log))
    }

    /// A FIFO at `path`.
    fn fifo(path: &Path) {
        use rustix::fs::{CWD, FileType, Mode, mknodat};
        mknodat(CWD, path, FileType::Fifo, Mode::from_raw_mode(0o600), 0).expect("a FIFO");
    }

    /// A folder at `path`.
    fn folder(path: &Path) {
        fs::create_dir(path).expect("a folder");
    }

    /// `text` padded with comment lines to exactly `size` bytes.
    fn padded(text: &str, size: usize) -> String {
        let mut padded = text.to_owned();
        while padded.len() < size {
            let left = size - padded.len();
            let line = match left {
                1 => "\n".to_owned(),
                2..80 => format!("#{}\n", "x".repeat(left - 2)),
                _ => format!("#{}\n", "x".repeat(78)),
            };
            padded.push_str(&line);
        }
        assert_eq!(padded.len(), size);
        padded
    }

    const SHELL_DEFAULTS: &str = "theme: shell.toml: missing; Omarchy's own defaults are used";

    // D79 (design, 2026-12-15): a FIFO or a folder in `colors.toml`'s or `shell.toml`'s place is
    // refused unread, with its line, and the read returns. Before, a FIFO froze the window, and
    // a folder was taken as missing with no line.
    #[test]
    fn a_fifo_or_a_folder_in_a_file_s_place_is_refused_and_the_read_returns() {
        for (case, make) in [("a FIFO", fifo as fn(&Path)), ("a folder", folder)] {
            let root = fresh("not-plain");
            make(&theme_dir(&root).join("colors.toml"));
            let (theme, lines) = load_returns(&root, None);
            assert_eq!(theme, None, "{case}");
            assert_eq!(
                lines,
                ["theme: colors.toml: can't be read (not a plain file); there is no Omarchy theme"],
                "{case}"
            );

            let root = fresh("not-plain");
            fs::write(theme_dir(&root).join("colors.toml"), COLORS).expect("colors");
            let (without, lines) = load_returns(&root, None);
            assert_eq!(lines, [SHELL_DEFAULTS], "{case}");
            make(&theme_dir(&root).join("shell.toml"));
            let (theme, lines) = load_returns(&root, None);
            assert_eq!(
                lines,
                [
                    "theme: shell.toml: can't be read (not a plain file); Omarchy's own defaults \
                     are used"
                ],
                "{case}"
            );
            // Omarchy's own defaults, as without the file.
            let tokens = |theme: Option<Theme>| theme.expect("a theme").tokens;
            assert_eq!(tokens(theme), tokens(without), "{case}");
            fs::remove_dir_all(&root).expect("cleaned");
        }
    }

    // D79: at most 1 MiB and one byte are read, so a file that grew past 1 MiB after its size was
    // checked is refused too.
    #[test]
    fn at_most_1_mib_and_one_byte_are_read() {
        let text = |size| padded("", size);
        assert_eq!(
            bounded(text(1_048_576).as_bytes()).expect("read"),
            Contents::Text(text(1_048_576))
        );
        assert_eq!(
            bounded(text(1_048_577).as_bytes()).expect("read"),
            Contents::Refused("more than 1048576 bytes".to_owned())
        );
        assert_eq!(
            bounded(&b"#\xff\n"[..]).expect("read"),
            Contents::Refused("not UTF-8".to_owned())
        );
        assert_eq!(
            bounded(&b""[..]).expect("read"),
            Contents::Text(String::new())
        );
    }

    // D79: a file of 1 MiB is read; one byte more is refused unread, with its line.
    #[test]
    fn a_file_over_1_mib_is_refused() {
        let root = fresh("size");
        let colors = theme_dir(&root).join("colors.toml");
        let shell = theme_dir(&root).join("shell.toml");
        fs::write(&colors, padded(COLORS, 1_048_576)).expect("colors");
        let (theme, lines) = load_returns(&root, None);
        assert!(theme.is_some());
        assert_eq!(lines, [SHELL_DEFAULTS]);
        fs::write(&colors, padded(COLORS, 1_048_577)).expect("colors");
        let (theme, lines) = load_returns(&root, None);
        assert_eq!(theme, None);
        assert_eq!(
            lines,
            [
                "theme: colors.toml: can't be read (more than 1048576 bytes); there is no Omarchy \
              theme"
            ]
        );

        fs::write(&colors, COLORS).expect("colors");
        fs::write(&shell, padded("[controls]\n", 1_048_576)).expect("shell");
        let (_, lines) = load_returns(&root, None);
        // Read: every key of the file is missing, and no line says it can't be read.
        assert!(
            lines.iter().all(|line| !line.contains("can't be read")),
            "{lines:?}"
        );
        assert!(!lines.contains(&SHELL_DEFAULTS.to_owned()), "{lines:?}");
        fs::write(&shell, padded("[controls]\n", 1_048_577)).expect("shell");
        let (_, lines) = load_returns(&root, None);
        assert_eq!(
            lines,
            [
                "theme: shell.toml: can't be read (more than 1048576 bytes); Omarchy's own \
              defaults are used"
            ]
        );
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // D79: a file whose bytes aren't UTF-8 is refused, with its line; before, it was taken as
    // missing with no line.
    #[test]
    fn a_file_that_isn_t_utf8_is_refused() {
        let root = fresh("utf8");
        let colors = theme_dir(&root).join("colors.toml");
        let mut bytes = COLORS.as_bytes().to_vec();
        bytes.extend_from_slice(b"# \xff\n");
        fs::write(&colors, &bytes).expect("colors");
        let (theme, lines) = load_returns(&root, None);
        assert_eq!(theme, None);
        assert_eq!(
            lines,
            ["theme: colors.toml: can't be read (not UTF-8); there is no Omarchy theme"]
        );
        fs::write(&colors, COLORS).expect("colors");
        fs::write(theme_dir(&root).join("shell.toml"), b"[controls]\n# \xff\n").expect("shell");
        let (theme, lines) = load_returns(&root, None);
        assert!(theme.is_some());
        assert_eq!(
            lines,
            ["theme: shell.toml: can't be read (not UTF-8); Omarchy's own defaults are used"]
        );
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // D79: a file the system won't open is refused with the system's own words. Skipped where the
    // tests can read it anyway, as root.
    #[test]
    fn a_file_the_system_refuses_is_named_in_its_words() {
        use std::os::unix::fs::PermissionsExt;
        let root = fresh("mode");
        let colors = theme_dir(&root).join("colors.toml");
        let shell = theme_dir(&root).join("shell.toml");
        fs::write(&colors, COLORS).expect("colors");
        fs::write(&shell, "[controls]\n").expect("shell");
        for file in [&colors, &shell] {
            fs::set_permissions(file, fs::Permissions::from_mode(0o000)).expect("mode 000");
        }
        if fs::read(&colors).is_ok() {
            eprintln!("skipped: these tests can read a file of mode 000");
            fs::remove_dir_all(&root).expect("cleaned");
            return;
        }
        let (theme, lines) = load_returns(&root, None);
        assert_eq!(theme, None);
        assert_eq!(
            lines,
            [
                "theme: colors.toml: can't be read (Permission denied (os error 13)); there is no \
              Omarchy theme"
            ]
        );
        fs::set_permissions(&colors, fs::Permissions::from_mode(0o600)).expect("mode 600");
        let (theme, lines) = load_returns(&root, None);
        assert!(theme.is_some());
        assert_eq!(
            lines,
            [
                "theme: shell.toml: can't be read (Permission denied (os error 13)); Omarchy's own \
              defaults are used"
            ]
        );
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // D79: a link is followed, as an open of a path follows one, and a link that names nothing
    // is a missing file.
    #[test]
    fn a_link_is_followed_and_one_that_names_nothing_is_missing() {
        let root = fresh("link");
        let elsewhere = root.join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("another folder");
        fs::write(theme_dir(&root).join("colors.toml"), COLORS).expect("colors");
        fs::write(
            elsewhere.join("shell.toml"),
            "[controls]\nnormal-fill-alpha = 0.5\n",
        )
        .expect("shell");
        std::os::unix::fs::symlink(
            elsewhere.join("shell.toml"),
            theme_dir(&root).join("shell.toml"),
        )
        .expect("a link");
        let (theme, lines) = load_returns(&root, None);
        assert_eq!(
            theme.expect("a theme").tokens.controls.normal_fill.alpha,
            0.5
        );
        assert!(!lines.contains(&SHELL_DEFAULTS.to_owned()), "{lines:?}");
        fs::remove_file(elsewhere.join("shell.toml")).expect("removed");
        let (theme, lines) = load_returns(&root, None);
        assert!(theme.is_some());
        assert_eq!(lines, [SHELL_DEFAULTS]);
        // `colors.toml` a link that names nothing: no Omarchy theme, and no line.
        fs::remove_file(theme_dir(&root).join("colors.toml")).expect("removed");
        std::os::unix::fs::symlink(root.join("nothing"), theme_dir(&root).join("colors.toml"))
            .expect("a link");
        let (theme, lines) = load_returns(&root, None);
        assert_eq!(theme, None);
        assert_eq!(lines, Vec::<String>::new());
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // D78 (design, 2026-12-15): the user's own `shell.toml`. Every folder and value is made up.

    /// A made-up theme's `shell.toml`, `[controls]` alone.
    const THEME_SHELL: &str = "[controls]\nnormal-fill-alpha = 0.04\n";

    /// A made-up state folder with a theme of [`COLORS`] and [`THEME_SHELL`], and an empty user's
    /// folder beside it, for one test.
    fn with_user(name: &str) -> (PathBuf, PathBuf) {
        let root = fresh(name);
        fs::write(theme_dir(&root).join("colors.toml"), COLORS).expect("colors");
        fs::write(theme_dir(&root).join("shell.toml"), THEME_SHELL).expect("shell");
        let config = root.join("config");
        fs::create_dir_all(&config).expect("the user's folder");
        (root, config)
    }

    /// The normal fill's alpha the theme gives.
    fn fill(theme: Option<Theme>) -> f64 {
        theme.expect("a theme").tokens.controls.normal_fill.alpha
    }

    // R1: followed, the user's file is merged over the theme's; not followed (no folder given),
    // it is never opened: a FIFO in its place gives no line and doesn't block.
    #[test]
    fn the_user_s_file_is_read_only_while_the_system_s_theme_is_followed() {
        let (root, config) = with_user("followed");
        let (alone, alone_lines) = load_returns(&root, None);
        assert_eq!(fill(alone), 0.04);
        fs::write(user_shell(&config), "[controls]\nnormal-fill-alpha = 0.5\n")
            .expect("the user's file");
        let (merged, lines) = load_returns(&root, Some(&config));
        assert_eq!(fill(merged), 0.5);
        assert_eq!(lines, alone_lines, "no line of its own");
        let (unread, lines) = load_returns(&root, None);
        assert_eq!(fill(unread), 0.04);
        assert_eq!(lines, alone_lines);
        fs::remove_file(user_shell(&config)).expect("removed");
        fifo(&user_shell(&config));
        let (unread, lines) = load_returns(&root, None);
        assert_eq!(fill(unread), 0.04);
        assert_eq!(lines, alone_lines);
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // R2: a theme folder with a `shell.toml` and another file but no `colors.toml` is no Omarchy
    // theme, logged as before, and the user's file beside it, a FIFO here, is never opened.
    #[test]
    fn without_colors_toml_the_user_s_file_is_never_opened() {
        let root = fresh("no-colors");
        fs::write(theme_dir(&root).join("shell.toml"), THEME_SHELL).expect("shell");
        fs::write(theme_dir(&root).join("preview.png"), "made up").expect("another file");
        let config = root.join("config");
        fs::create_dir_all(&config).expect("the user's folder");
        fifo(&user_shell(&config));
        let state = root.clone();
        let (theme, lines) = returns(move |log| LiveTheme::first(Some(&state), Some(&config), log));
        assert_eq!(theme, None);
        assert_eq!(lines, ["theme: no Omarchy theme"]);
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // R3: the user's `shell.toml` a link to a file in another folder is read; a link that names
    // nothing is a missing file, with no line.
    #[test]
    fn the_user_s_file_may_be_a_link() {
        let (root, config) = with_user("user-link");
        let (_, alone_lines) = load_returns(&root, None);
        let elsewhere = root.join("dotfiles");
        fs::create_dir_all(&elsewhere).expect("another folder");
        fs::write(
            elsewhere.join("shell.toml"),
            "[controls]\nnormal-fill-alpha = 0.5\n",
        )
        .expect("the linked file");
        std::os::unix::fs::symlink(elsewhere.join("shell.toml"), user_shell(&config))
            .expect("a link");
        let (theme, lines) = load_returns(&root, Some(&config));
        assert_eq!(fill(theme), 0.5);
        assert_eq!(lines, alone_lines);
        fs::remove_file(elsewhere.join("shell.toml")).expect("removed");
        let (theme, lines) = load_returns(&root, Some(&config));
        assert_eq!(fill(theme), 0.04);
        assert_eq!(lines, alone_lines, "missing: no line");
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // R4 for the user's file: each of D79's refusals gives its own line, the theme as without the
    // file, and the read returns; 1 MiB is read.
    #[test]
    fn the_user_s_file_is_refused_as_the_theme_s_are() {
        use std::os::unix::fs::PermissionsExt;
        let (root, config) = with_user("user-refused");
        let (alone, alone_lines) = load_returns(&root, None);
        let alone = alone.expect("a theme").tokens;
        let file = user_shell(&config);
        let refused = |why: &str| {
            let (theme, lines) = load_returns(&root, Some(&config));
            assert_eq!(theme.expect("a theme").tokens, alone, "{why}");
            let mut want = alone_lines.clone();
            want.insert(
                0,
                format!(
                    "theme: ~/.config/omarchy/shell.toml: can't be read ({why}); it isn't used"
                ),
            );
            assert_eq!(lines, want, "{why}");
        };
        fifo(&file);
        refused("not a plain file");
        fs::remove_file(&file).expect("removed");
        folder(&file);
        refused("not a plain file");
        fs::remove_dir(&file).expect("removed");
        let user = "[controls]\nnormal-fill-alpha = 0.5\n";
        fs::write(&file, padded(user, 1_048_576)).expect("1 MiB");
        assert_eq!(fill(load_returns(&root, Some(&config)).0), 0.5);
        fs::write(&file, padded(user, 1_048_577)).expect("1 MiB and a byte");
        refused("more than 1048576 bytes");
        fs::write(&file, b"[controls]\n# \xff\n").expect("not UTF-8");
        refused("not UTF-8");
        fs::write(&file, user).expect("the user's file");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("mode 000");
        if fs::read(&file).is_err() {
            refused("Permission denied (os error 13)");
        } else {
            eprintln!("skipped: these tests can read a file of mode 000");
        }
        fs::remove_dir_all(&root).expect("cleaned");
    }

    // R5: following, the user's folder is watched (the nearest existing folder above it while it
    // is missing), and the folder of each file a linked `shell.toml` names; not following, the
    // state's folders alone.
    #[test]
    fn the_user_s_folder_is_watched_while_followed() {
        let (state, _) = with_user("user-watched");
        let mine = watched(&state, None);
        assert_eq!(
            mine,
            [state.clone(), state.join("current"), theme_dir(&state)]
        );
        // A made-up home folder of its own, apart from the state's.
        let root = fs::canonicalize(fresh("user-watched-home")).expect("a folder");
        let config = root.join("home").join(".config").join("omarchy");
        let with = |extra: &[PathBuf]| [mine.as_slice(), extra].concat();
        // Missing: the nearest existing folder above it.
        assert_eq!(
            watched(&state, Some(&config)),
            with(std::slice::from_ref(&root))
        );
        fs::create_dir_all(root.join("home")).expect("home");
        assert_eq!(watched(&state, Some(&config)), with(&[root.join("home")]));
        fs::create_dir_all(&config).expect("the user's folder");
        assert_eq!(
            watched(&state, Some(&config)),
            with(std::slice::from_ref(&config))
        );
        // A link to a file beside it: no folder twice.
        std::os::unix::fs::symlink("shell-dark.toml", user_shell(&config)).expect("a link");
        assert_eq!(
            watched(&state, Some(&config)),
            with(std::slice::from_ref(&config))
        );
        fs::remove_file(user_shell(&config)).expect("removed");
        // A link elsewhere: the folder of the file it names, and of each link after it, a
        // relative one read from its own folder; a folder that is missing, the nearest one above.
        let dotfiles = root.join("dotfiles");
        fs::create_dir_all(&dotfiles).expect("dotfiles");
        std::os::unix::fs::symlink("../../../dotfiles/shell.toml", user_shell(&config))
            .expect("a link");
        std::os::unix::fs::symlink("themes/dark.toml", dotfiles.join("shell.toml"))
            .expect("a second link");
        assert_eq!(
            watched(&state, Some(&config)),
            with(&[config.clone(), dotfiles.clone()])
        );
        fs::create_dir_all(dotfiles.join("themes")).expect("themes");
        assert_eq!(
            watched(&state, Some(&config)),
            with(&[config.clone(), dotfiles.clone(), dotfiles.join("themes")])
        );
        // Not followed: the state's folders alone.
        assert_eq!(watched(&state, None), mine);
        fs::remove_dir_all(&root).expect("cleaned");
        fs::remove_dir_all(&state).expect("cleaned");
    }
}
