//! `opendeepcool`: the settings app (Phase 10). One window per user (GTK's default), which
//! mirrors the cooler and changes its settings through the service.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use gtk::gio;
use gtk::prelude::*;
use odc_app::client::{Client, Places};
use odc_app::flags::{self, Flags};
use odc_app::pci_ids;
use odc_app::startup::PKEXEC;
use odc_app::theme::Tokens;
use odc_app::ui::omarchy::LiveTheme;
use odc_app::ui::window::Window;

const APP_ID: &str = "io.github.dtmarangoni.OpenDeepCool";

/// The Omarchy state folder: `--omarchy-state`, or `~/.local/state/omarchy`.
fn state_dir(flags: &Flags) -> Option<PathBuf> {
    flags.omarchy_state.clone().or_else(|| {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state/omarchy"))
    })
}

/// The folder of the user's own `shell.toml` (`docs/design/settings-app.md`, D78), from the flags
/// and `HOME`'s value: `--omarchy-config`; none when a test gives another of its flags without
/// it, so no test reads the account's own file; else `$HOME/.config/omarchy`, as Omarchy's shell
/// finds it (`XDG_CONFIG_HOME` doesn't count); none without `HOME`.
fn config_dir(flags: &Flags, home: Option<OsString>) -> Option<PathBuf> {
    if let Some(config) = &flags.omarchy_config {
        return Some(config.clone());
    }
    if flags.testing() {
        return None;
    }
    home.map(|home| PathBuf::from(home).join(".config/omarchy"))
}

fn log(line: &str) {
    eprintln!("opendeepcool: {line}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flags = match flags::parse(&args) {
        Ok(flags) => flags,
        Err(error) => {
            eprintln!("opendeepcool: {error}\n{}", flags::USAGE);
            return ExitCode::from(2);
        }
    };
    // The bug report needs no window, no service and no display (docs/spec/report.md).
    if flags.report {
        print!("{}", odc_app::report::build(&mut odc_app::report::System));
        return ExitCode::SUCCESS;
    }
    // A test's app never hands over to the user's own (decisions log D47).
    let app_flags = if flags.testing() {
        gio::ApplicationFlags::NON_UNIQUE
    } else {
        gio::ApplicationFlags::empty()
    };
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(app_flags)
        .build();
    app.connect_activate(move |app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }
        let state = state_dir(&flags);
        let config = config_dir(&flags, std::env::var_os("HOME"));
        let omarchy =
            LiveTheme::first(state.as_deref(), config.as_deref(), &log).map(|theme| theme.tokens);
        let client = Client::new();
        if let Some(path) = &flags.frame_log
            && let Err(e) = client.log_frames(path)
        {
            log(&format!("the frame log {}: {e}", path.display()));
        }
        let window = Window::new(
            app,
            client.sink(),
            PathBuf::from(pci_ids::PATH),
            &omarchy.unwrap_or_else(|| Tokens::default_theme(true)),
        );
        window.omarchy_theme(omarchy);
        if let Some(live) = LiveTheme::follow(&window, state, config, omarchy, log) {
            window.keep(live);
        }
        client.start(
            window.clone(),
            Places {
                system: flags.service_address.clone(),
                user: flags.user_bus_address.clone(),
                pkexec: flags
                    .pkexec
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(PKEXEC)),
            },
        );
        // No focus ring until a key asks for one: a window opened by the keyboard would show it
        // on its first control, a stray frame around it (Task 56).
        window.widget().set_focus_visible(false);
        window.widget().present();
    });
    // GTK reads no arguments: the flags are the app's own.
    app.run_with_args::<&str>(&[]).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    // D78 (design, 2026-12-15): the user's folder, from the flags and `HOME` alone.
    #[test]
    fn the_user_s_folder_is_the_flag_s_or_home_s_and_no_other_test_s() {
        let home = || Some(OsString::from("/made-up/home"));
        let flags = |list: &[&str]| {
            let list: Vec<String> = list.iter().map(|a| (*a).to_owned()).collect();
            flags::parse(&list).expect("read")
        };
        assert_eq!(
            config_dir(&flags(&[]), home()),
            Some(PathBuf::from("/made-up/home/.config/omarchy"))
        );
        assert_eq!(config_dir(&flags(&[]), None), None, "no HOME");
        let given = flags(&["--omarchy-config", "/made-up/config"]);
        assert_eq!(
            config_dir(&given, home()),
            Some(PathBuf::from("/made-up/config"))
        );
        assert_eq!(
            config_dir(&given, None),
            Some(PathBuf::from("/made-up/config"))
        );
        for other in [
            &["--omarchy-state", "/made-up/state"][..],
            &["--service-address", "unix:path=/made-up/bus"],
            &["--frame-log", "/made-up/frames.log"],
            &["--user-bus-address", "unix:path=/made-up/user"],
            &["--pkexec", "/made-up/pkexec"],
        ] {
            assert_eq!(config_dir(&flags(other), home()), None, "{other:?}");
        }
        let both = flags(&[
            "--omarchy-state",
            "/made-up/state",
            "--omarchy-config=/made-up/config",
        ]);
        assert_eq!(
            config_dir(&both, home()),
            Some(PathBuf::from("/made-up/config"))
        );
    }
}
