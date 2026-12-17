//! The service checks (Phase 7 plan, Task 9), `--only service`. The real, sandboxed dev service
//! drives the cooler through one example of each listed mode, in each unit it shows, and of each
//! test type, one variant of each scenario type a run can drive for each kind of mode, a
//! five-minute timing run and the start check, unattended and compared with the expected frames;
//! afterwards the owner's settings are as they were found. `--modes` limits the examples and the
//! scenarios to its modes (Phase 8 plan, Task 3).
//! Without a dev service, the examples and scenarios run through the engine in process, the
//! timing through the engine's own loop, and the start check against a made-up journal and
//! recording (rule 10: one from the owner's PC would name its drivers).

use std::collections::HashMap;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::thread;
use std::time::{Duration, Instant};

use odc_ipc::{OpenDeepCoolProxy, State, WindowCorners, WindowOpacity};
use odc_protocol::{Frame, Message, encode_frame, startup_report};
use odc_render::{Kind as ModeKind, Marquee, Mode as RenderMode, Unit as RenderUnit, Values};
use odc_render::{mode_info, picture};
use odc_sensors::{Exact, Metric, Reading, Snapshot, Unavailable};
use odc_service::engine::{Apply, Engine, Published, Requests};
use odc_service::runtime::{Outputs, Progress, Slot, SystemTicker, run_engine};
use odc_service::settings::Settings;
use odc_service::status::Status;
use odc_service::status::{FIRST_READINGS, parse_first_readings};
use odc_testkit::expected::{
    Case, Change, Kind, Reset, Scenario, Unit, load_mode, load_unavailable, mode_scenarios,
};
use odc_testkit::hardware::{Capability, DEV_UNIT, Mode, Probe, Roots, Summary, probe};
use odc_testkit::sysfs::lp360_usb;

use crate::plays::{
    Current, FLUSHED_WITHIN, Plan, TICK, message, override_args, play_engine, play_real,
    recorded_by_tick, recording_lines,
};
use crate::session::Session;

/// The timing run (owner, 2026-10-27; solution review P7-13): about 5 minutes at 100 ms.
const TIMING_TICKS: u64 = 3000;

/// DeepCreative's captured mean interval (`docs/spec/protocol.md`, Timing), in ms.
const MEAN_WITHIN: (f64, f64) = (99.98, 100.06);

/// Every interval between two frames, in ms: no frame dropped or doubled.
const EACH_WITHIN: (f64, f64) = (50.0, 150.0);

/// Runs the checks for `modes`, which the flags checked are drawn by this build.
pub fn run(roots: &Roots, tick: Duration, modes: &[u16], summary: &mut Summary) {
    match probe(Capability::DevService, roots) {
        Probe::Real => {
            summary.mode(Capability::DevService, Mode::Real);
            real(roots, modes, summary);
        }
        Probe::Absent { reason } => {
            summary.mode(Capability::DevService, Mode::Fake { reason });
            fake(tick, modes, summary);
        }
        Probe::Unusable { reason, fix } => {
            summary.mode(
                Capability::DevService,
                Mode::Failed {
                    reason: reason.clone(),
                },
            );
            summary.check("service", Err(format!("{reason}; fix: {fix}")));
        }
    }
}

/// Where a scenario type runs on the real service, or why it runs only in process, where it
/// passes too: S25 needs a second GPU to switch to (owner, 2026-11-04).
pub(crate) fn real_or_why(id: &str, gpus: usize, switch: bool) -> Result<(), &'static str> {
    match id {
        "S17" => Err("a start-up needs a restart, which needs root: the start check covers it"),
        "S22" => Err("a missed tick needs a stalled engine"),
        "S25" if gpus < 2 => Err("this PC has one GPU"),
        "S18" if !switch => Err("the cooler's USB switch isn't usable"),
        _ => Ok(()),
    }
}

/// The owner's settings as the run found them, set back when it ends, however it ends.
pub(crate) struct Restore<'a> {
    pub(crate) session: &'a Session,
    pub(crate) state: State,
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        let mut said = Vec::new();
        if let Err(e) = zbus::block_on(self.session.dev().clear_override()) {
            said.push(format!("ClearOverride: {e}"));
        }
        said.extend(set_settings(self.session.main(), &self.state));
        for line in said {
            eprintln!("odc-e2e: the owner's settings weren't all set back: {line}");
        }
    }
}

/// Sets each setting `state` holds through the main interface's setters, in an order that lets
/// each take: the unit and rotation, the mode, the GPU, Music's and the window's. What was
/// refused, said; nothing when every setter took its value.
pub(crate) fn set_settings(main: &OpenDeepCoolProxy<'_>, state: &State) -> Vec<String> {
    let mut said = Vec::new();
    if let Some(unit) = state.temperature_unit
        && let Err(e) = zbus::block_on(main.set_temperature_unit(unit.as_str()))
    {
        said.push(format!("SetTemperatureUnit: {e}"));
    }
    if let Some(rotation) = state.rotation
        && let Err(e) = zbus::block_on(main.set_rotation(rotation))
    {
        said.push(format!("SetRotation: {e}"));
    }
    if let Some(mode) = state.mode
        && let Err(e) = zbus::block_on(main.set_mode(mode))
    {
        said.push(format!("SetMode: {e}"));
    }
    // Empty for Automatic.
    if let Some(gpu) = &state.chosen_gpu
        && let Err(e) = zbus::block_on(main.choose_gpu(gpu))
    {
        said.push(format!("ChooseGpu: {e}"));
    }
    if let Some(peaks) = state.music_peaks
        && let Err(e) = zbus::block_on(main.set_music_peaks(peaks))
    {
        said.push(format!("SetMusicPeaks: {e}"));
    }
    if let Some(stop) = state.music_bar_fall
        && let Err(e) = zbus::block_on(main.set_music_bar_fall(stop.as_str()))
    {
        said.push(format!("SetMusicBarFall: {e}"));
    }
    if let Some(stop) = state.music_peak_fall
        && let Err(e) = zbus::block_on(main.set_music_peak_fall(stop.as_str()))
    {
        said.push(format!("SetMusicPeakFall: {e}"));
    }
    if let Some(system) = state.use_system_theme
        && let Err(e) = zbus::block_on(main.set_use_system_theme(system))
    {
        said.push(format!("SetUseSystemTheme: {e}"));
    }
    if let Some(dark) = state.dark_theme
        && let Err(e) = zbus::block_on(main.set_dark_theme(dark))
    {
        said.push(format!("SetDarkTheme: {e}"));
    }
    if let Some(opacity) = state.window_opacity
        && let Err(e) = zbus::block_on(main.set_window_opacity(opacity.as_str()))
    {
        said.push(format!("SetWindowOpacity: {e}"));
    }
    if let Some(corners) = state.window_corners
        && let Err(e) = zbus::block_on(main.set_window_corners(corners.as_str()))
    {
        said.push(format!("SetWindowCorners: {e}"));
    }
    said
}

/// The settings in `state`, what the user chose, and none of what the PC reads: the keys
/// [`set_settings`] sets.
pub(crate) fn settings_of(state: &State) -> State {
    State {
        mode: state.mode,
        rotation: state.rotation,
        temperature_unit: state.temperature_unit,
        chosen_gpu: state.chosen_gpu.clone(),
        music_peaks: state.music_peaks,
        music_bar_fall: state.music_bar_fall,
        music_peak_fall: state.music_peak_fall,
        use_system_theme: state.use_system_theme,
        dark_theme: state.dark_theme,
        window_opacity: state.window_opacity,
        window_corners: state.window_corners,
        ..State::default()
    }
}

/// The service's GPUs by PCI address, best first.
pub(crate) fn gpu_addresses(state: &State) -> Vec<String> {
    state
        .gpus
        .iter()
        .flatten()
        .map(|gpu| gpu.pci.clone())
        .collect()
}

/// The two theme settings the service keeps for the app (Phase 11a Task 10): each setter changes
/// its own key and nothing else, which `GetState` says; the run's [`Restore`] sets the values it
/// found back.
fn theme_settings(session: &Session) -> Result<String, String> {
    let main = session.main();
    let before = state(session)?;
    let (Some(system), Some(dark)) = (before.use_system_theme, before.dark_theme) else {
        return Err("GetState has no UseSystemTheme or no DarkTheme".to_owned());
    };
    zbus::block_on(main.set_use_system_theme(!system))
        .map_err(|e| format!("SetUseSystemTheme: {e}"))?;
    let one = state(session)?;
    if (one.use_system_theme, one.dark_theme) != (Some(!system), Some(dark)) {
        return Err(format!(
            "SetUseSystemTheme({}) gave {:?} and {:?}",
            !system, one.use_system_theme, one.dark_theme
        ));
    }
    zbus::block_on(main.set_dark_theme(!dark)).map_err(|e| format!("SetDarkTheme: {e}"))?;
    let two = state(session)?;
    if (two.use_system_theme, two.dark_theme) != (Some(!system), Some(!dark)) {
        return Err(format!(
            "SetDarkTheme({}) gave {:?} and {:?}",
            !dark, two.use_system_theme, two.dark_theme
        ));
    }
    // The window's two (Phase 11a Task 49): each setter changes its own key only, an unknown
    // word is refused and changes nothing.
    let (Some(opacity), Some(corners)) = (before.window_opacity, before.window_corners) else {
        return Err("GetState has no WindowOpacity or no WindowCorners".to_owned());
    };
    let other_opacity = if opacity == WindowOpacity::Glassy {
        WindowOpacity::Transparent
    } else {
        WindowOpacity::Glassy
    };
    let other_corners = if corners == WindowCorners::Sharp {
        WindowCorners::Rounded
    } else {
        WindowCorners::Sharp
    };
    zbus::block_on(main.set_window_opacity(other_opacity.as_str()))
        .map_err(|e| format!("SetWindowOpacity: {e}"))?;
    let three = state(session)?;
    if (three.window_opacity, three.window_corners) != (Some(other_opacity), Some(corners)) {
        return Err(format!(
            "SetWindowOpacity({}) gave {:?} and {:?}",
            other_opacity.as_str(),
            three.window_opacity,
            three.window_corners
        ));
    }
    zbus::block_on(main.set_window_corners(other_corners.as_str()))
        .map_err(|e| format!("SetWindowCorners: {e}"))?;
    let four = state(session)?;
    if (four.window_opacity, four.window_corners) != (Some(other_opacity), Some(other_corners)) {
        return Err(format!(
            "SetWindowCorners({}) gave {:?} and {:?}",
            other_corners.as_str(),
            four.window_opacity,
            four.window_corners
        ));
    }
    if zbus::block_on(main.set_window_opacity("frosted")).is_ok()
        || zbus::block_on(main.set_window_corners("round")).is_ok()
    {
        return Err("an unknown window word was accepted".to_owned());
    }
    let five = state(session)?;
    if (five.window_opacity, five.window_corners) != (four.window_opacity, four.window_corners) {
        return Err("a refused window word changed a setting".to_owned());
    }
    // Nothing else changed: the display is the owner's, as it was.
    if (five.mode, five.rotation, five.temperature_unit)
        != (before.mode, before.rotation, before.temperature_unit)
    {
        return Err("a theme setting changed the mode, the rotation or the unit".to_owned());
    }
    Ok(format!(
        "system theme {system} to {}, dark {dark} to {}, window {} to {} and {} to {}, \
         unknown words refused, the rest as it was",
        !system,
        !dark,
        opacity.as_str(),
        other_opacity.as_str(),
        corners.as_str(),
        other_corners.as_str()
    ))
}

/// The modes the readings check shows: a Load and a Temperature mode, two values each, in °C.
const READINGS_MODES: [u16; 2] = [4, 9];

/// How long `Readings` may take to show what an override gave: a tick or two.
const READINGS_WITHIN: Duration = Duration::from_secs(3);

/// A reading for each metric but CPU Power, each its own value (one a fraction, one with a
/// single digit), so a swapped pair shows; CPU Power has none.
fn readings_set() -> Vec<(String, Option<Exact>)> {
    vec![
        ("CPU Temperature".to_owned(), Exact::new(57_250, 1000)),
        ("CPU Usage".to_owned(), Some(Exact::whole(42))),
        ("CPU Power".to_owned(), None),
        ("Gpu temperature".to_owned(), Exact::new(38_500, 1000)),
        ("Gpu usage".to_owned(), Some(Exact::whole(7))),
        ("Gpu power".to_owned(), Some(Exact::whole(65))),
        ("Memory Load".to_owned(), Some(Exact::whole(63))),
    ]
}

/// The picture `odc_render` draws from a `Readings` map, in °C, at home: what a client draws the
/// cooler's picture from, and what the service must have drawn.
fn readings_frame(mode: u16, readings: &HashMap<String, (i64, u64)>) -> Result<Frame, String> {
    let mut values = Values::new();
    for metric in Metric::ALL {
        if let Some(&(num, den)) = readings.get(metric.spec_name()) {
            let exact = Exact::new(num, den)
                .ok_or_else(|| format!("{}: a denominator of 0", metric.spec_name()))?;
            values.set(metric, Some(exact));
        }
    }
    let shown = RenderMode::new(mode).ok_or_else(|| format!("{mode} isn't a mode"))?;
    let picture = picture(shown, &values, RenderUnit::Celsius)
        .ok_or_else(|| format!("mode {mode} has no picture of values"))?;
    Ok(picture.frame_at(picture.home()))
}

/// The readings the service tells the settings app (Phase 11a Task 13; `docs/spec/dbus.md`,
/// State, `Readings`): after an override with a value for each metric but one, `GetState` says
/// exactly those fractions, the metric with no value left out, and the picture `odc_render`
/// draws from them is the frame the service wrote, in each of two modes.
fn readings_real(session: &Session) -> Result<String, String> {
    let (main, dev) = (session.main(), session.dev());
    let set = readings_set();
    for mode in READINGS_MODES {
        let said = |call: &str, e: odc_ipc::Error| format!("mode {mode}: {call}: {e}");
        let (values, unavailable) = override_args(&set, mode, &[]);
        zbus::block_on(main.set_rotation(0)).map_err(|e| said("SetRotation", e))?;
        zbus::block_on(main.set_temperature_unit("celsius"))
            .map_err(|e| said("SetTemperatureUnit", e))?;
        let synced = zbus::block_on(dev.override_readings(values.clone(), unavailable))
            .map_err(|e| said("OverrideReadings", e))?;
        zbus::block_on(main.set_mode(u32::from(mode))).map_err(|e| said("SetMode", e))?;
        let until = Instant::now() + READINGS_WITHIN;
        let told = loop {
            let told = state(session)?.readings;
            if told.as_ref() == Some(&values) || Instant::now() > until {
                break told;
            }
            thread::sleep(TICK / 2);
        };
        if told.as_ref() != Some(&values) {
            return Err(format!(
                "mode {mode}: Readings are {told:?}, not the override's {values:?}"
            ));
        }
        // Three ticks of the picture, once the mode has been shown from home for a while.
        let (first, len) = (synced + 3, 3);
        thread::sleep(TICK * u32::try_from(len + 6).expect("a few ticks") + FLUSHED_WITHIN);
        let want = vec![Message::Frame(readings_frame(mode, &values)?)];
        for (n, written) in recorded_by_tick(first, usize::try_from(len).expect("3"))?
            .iter()
            .enumerate()
        {
            if *written != want {
                return Err(format!(
                    "mode {mode}, tick {}: the service wrote {} message(s), not the one picture \
                     of its Readings",
                    first + n as u64,
                    written.len()
                ));
            }
        }
    }
    Ok(format!(
        "modes {READINGS_MODES:?}: Readings are the override's exact fractions (6 of 7 metrics; \
         CPU Power, with no value, left out), and the picture drawn from them is each tick's \
         frame"
    ))
}

/// [`readings_real`] without a dev service: the engine and the status it feeds, in process.
fn readings_fake() -> Result<String, String> {
    let set = readings_set();
    let snapshot =
        Snapshot::new(
            |metric| match set.iter().find(|(name, _)| name == metric.spec_name()) {
                Some((_, Some(exact))) => Reading::Value(*exact),
                _ => Reading::Unavailable(Unavailable::NotYet),
            },
        );
    let (values, _) = override_args(&set, 4, &[]);
    for mode in READINGS_MODES {
        let mut engine = Engine::new(
            Settings {
                mode,
                ..Settings::default()
            },
            snapshot.clone(),
        );
        let frame = engine
            .tick(None, None, false)
            .frame
            .ok_or("the first tick drew no frame")?;
        let mut status = Status::default();
        status.from_engine(&engine);
        let told = status.readings();
        if told != values {
            return Err(format!(
                "mode {mode}: the status says {told:?}, not {values:?}"
            ));
        }
        if readings_frame(mode, &told)? != frame {
            return Err(format!(
                "mode {mode}: the picture of the readings isn't the engine's frame"
            ));
        }
    }
    Ok(format!(
        "in process, modes {READINGS_MODES:?}: the status's readings are the exact fractions, \
         CPU Power left out, and their picture is the engine's frame"
    ))
}

pub(crate) fn state(session: &Session) -> Result<State, String> {
    let dict = zbus::block_on(session.main().get_state()).map_err(|e| format!("GetState: {e}"))?;
    State::from_dict(&dict).map_err(|e| format!("GetState: {e}"))
}

fn real(roots: &Roots, modes: &[u16], summary: &mut Summary) {
    let session = match Session::begin() {
        Ok(session) => session,
        Err(e) => return summary.check("service", Err(e)),
    };
    let found = match state(&session) {
        Ok(found) => found,
        Err(e) => return summary.check("service", Err(e)),
    };
    // First, before anything changes: the access this PC gives (`GetState` has just answered
    // for this session), then the instance's own start.
    summary.check("service_access", crate::access::real());
    summary.check("service_start", start_real(&found));
    let current = Current {
        chosen_gpu: found.chosen_gpu.clone().filter(|pci| !pci.is_empty()),
        gpus: gpu_addresses(&found),
    };
    // A scenario runs when the service offers every mode it shows.
    let offered = found.available_modes.clone().unwrap_or_default();
    let accepted = |mode: u16| offered.contains(&u32::from(mode));
    let plans = scenario_plans(modes, &accepted);
    let _restore = Restore {
        session: &session,
        state: found,
    };
    summary.check("service_timing", timing_real(&session));
    summary.check("service_durations", durations(&session));
    summary.check("service_theme", theme_settings(&session));
    summary.check("service_readings", readings_real(&session));

    let switch = lp360_usb(&roots.sysfs)
        .map(|usb| usb.join("authorized"))
        .filter(|_| probe(Capability::Lp360Reconnect, roots) == Probe::Real);
    let started = Instant::now();
    for (name, plan) in examples(modes) {
        let result = plan.and_then(|plan| play_real(&session, &plan, &current, None));
        summary.check(&name, result);
    }
    for (id, name, plan) in plans {
        let result = match real_or_why(&id, current.gpus.len(), switch.is_some()) {
            Ok(()) => play_real(&session, &plan, &current, switch.as_deref()),
            Err(why) => play_engine(&plan).map(|note| format!("in process: {why}; {note}")),
        };
        summary.check(&name, result);
    }
    println!(
        "odc-e2e: the service's examples and scenarios took {} s",
        started.elapsed().as_secs()
    );
}

fn fake(tick: Duration, modes: &[u16], summary: &mut Summary) {
    summary.check("service_access", crate::access::fake());
    summary.check("service_start", start_fake());
    summary.check("service_timing", timing_fake(tick));
    summary.check("service_readings", readings_fake());
    for (name, plan) in examples(modes) {
        let result = plan.and_then(|plan| play_engine(&plan));
        summary.check(&name, result);
    }
    for (_, name, plan) in scenario_plans(modes, &|_| true) {
        summary.check(&name, play_engine(&plan));
    }
}

/// The beat train of `service_mode_23_signal`: its big moves take the Dancer through poses 3 to
/// 10.
pub(crate) const DANCE: &str =
    "beat train, bass 0.62 for a tick, then 1 silent: just above a big move";

/// One example of each of `modes`, value set 2 upright, in each unit the mode shows, and of each
/// further test type among them: a rotated case, a scrolling case's whole cycle, and a dash case
/// (Phase 7 plan, Task 9). A listed mode with no scrolling or dash case leaves that type out. A
/// Music mode without values has one case per rotation, in silence: the spectrum's floor line,
/// an emoji's whole loop, the Dancer standing still; mode 13 also plays a test signal through
/// `OverrideAudio` (Phase 9 plan, Task 5), and mode 23 a beat train its Dancer moves to (Task 9).
fn examples(modes: &[u16]) -> Vec<(String, Result<Plan, String>)> {
    let case = |mode: u16, rotation: u8, unit: Option<Unit>, index: usize| {
        let no_values = RenderMode::new(mode).is_some_and(|m| mode_info(m).metrics.is_empty());
        let index = if no_values { 0 } else { index };
        let file = load_mode(mode);
        let case: &Case = file
            .cases
            .iter()
            .filter(|c| c.rotation.setting() == rotation && c.unit == unit)
            .nth(index)
            .ok_or_else(|| format!("mode-{mode:03}.txt: no value set {}", index + 1))?;
        Plan::of_case(mode, case)
    };
    let mut examples: Vec<(String, Result<Plan, String>)> = Vec::new();
    for &mode in modes {
        let mut units: Vec<Option<Unit>> = Vec::new();
        for c in &load_mode(mode).cases {
            if !units.contains(&c.unit) {
                units.push(c.unit);
            }
        }
        for unit in units {
            let name = match unit {
                Some(Unit::Fahrenheit) => format!("service_mode_{mode}_fahrenheit"),
                _ => format!("service_mode_{mode}"),
            };
            examples.push((name, case(mode, 0, unit, 1)));
        }
    }
    if modes.contains(&13) {
        examples.push((
            "service_mode_13_signal".into(),
            Plan::of_signal("column 7 centre, -20 dBFS"),
        ));
    }
    if modes.contains(&23) {
        examples.push(("service_mode_23_signal".into(), Plan::of_dance(DANCE)));
    }
    if let Some(&first) = modes.first() {
        let unit = load_mode(first).cases.first().and_then(|c| c.unit);
        examples.push(("service_rotated".into(), case(first, 1, unit, 1)));
    }
    let scrolling = modes.iter().find_map(|&mode| {
        let file = load_mode(mode);
        file.cases
            .iter()
            .find(|c| c.rotation.setting() == 0 && matches!(c.kind, Kind::Scrolling(_)))
            .map(|c| Plan::of_case(mode, c))
    });
    if let Some(plan) = scrolling {
        examples.push(("service_scrolling".into(), plan));
    }
    let dashes = load_unavailable()
        .into_iter()
        .find(|(mode, c)| modes.contains(mode) && c.rotation.setting() == 0);
    if let Some((mode, c)) = dashes {
        examples.push(("service_dashes".into(), Plan::of_case(mode, &c)));
    }
    examples
}

/// The modes a scenario needs the service to offer: the one it starts in, each it switches into,
/// and each it asks the service to refuse as unavailable (S23).
fn shown_modes(scenario: &Scenario) -> impl Iterator<Item = u16> + '_ {
    let others = scenario
        .ticks
        .iter()
        .flat_map(|t| &t.changes)
        .filter_map(|c| match c {
            Change::Reset(Reset::Mode(m)) => Some(*m),
            Change::Refused { mode, reason } if reason.contains("unavailable") => Some(*mode),
            _ => None,
        });
    std::iter::once(scenario.mode).chain(others)
}

/// The first variant of each scenario type, for each kind of mode among `modes` (a unit change
/// resets a Temperature mode and is only saved in Load or Power), mode by mode in file order: its
/// type, the check's name, and the plan. A scenario that shows a mode `accepted` refuses is left
/// out. Load's checks keep Phase 7's names, `service_S1`; the others name their kind,
/// `service_S15_temperature`, `service_S14_music`.
pub(crate) fn scenario_plans(
    modes: &[u16],
    accepted: &dyn Fn(u16) -> bool,
) -> Vec<(String, String, Plan)> {
    let mut seen = Vec::new();
    let mut plans = Vec::new();
    for scenario in modes.iter().flat_map(|&mode| mode_scenarios(mode)) {
        if !shown_modes(&scenario).all(accepted) {
            continue;
        }
        let id = scenario.heading.trim_start_matches("## ");
        let id = id.split(' ').next().unwrap_or(id).to_owned();
        let kind = RenderMode::new(scenario.mode).map(|m| mode_info(m).kind);
        let name = match kind {
            Some(ModeKind::Temperature) => format!("service_{id}_temperature"),
            Some(ModeKind::Power) => format!("service_{id}_power"),
            Some(ModeKind::Music) => format!("service_{id}_music"),
            _ => format!("service_{id}"),
        };
        if seen.contains(&name) {
            continue;
        }
        seen.push(name.clone());
        plans.push((id, name, Plan::of_scenario(&scenario)));
    }
    plans
}

fn millis(ns: u64) -> f64 {
    ns as f64 / 1e6
}

/// p50, p99 and the maximum of `values` in ms.
fn spread(values: &mut [f64]) -> String {
    values.sort_by(f64::total_cmp);
    if values.is_empty() {
        return "none".into();
    }
    let at = |q: usize| values[(values.len() * q / 100).min(values.len() - 1)];
    format!(
        "p50 {:.2} ms, p99 {:.2} ms, max {:.2} ms",
        at(50),
        at(99),
        values[values.len() - 1]
    )
}

/// The intervals between frames written at `times` (ns), checked against DeepCreative's.
fn intervals(times: &[u64], bounds_mean: (f64, f64)) -> Result<String, String> {
    let mut gaps: Vec<f64> = times.windows(2).map(|w| millis(w[1] - w[0])).collect();
    if gaps.is_empty() {
        return Err("fewer than two frames".into());
    }
    let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
    if let Some(bad) = gaps
        .iter()
        .find(|g| !(EACH_WITHIN.0..=EACH_WITHIN.1).contains(*g))
    {
        return Err(format!(
            "an interval of {bad:.2} ms, outside {}–{} ms: a frame dropped or doubled",
            EACH_WITHIN.0, EACH_WITHIN.1
        ));
    }
    if !(bounds_mean.0..=bounds_mean.1).contains(&mean) {
        return Err(format!(
            "mean interval {mean:.3} ms, outside {}–{} ms",
            bounds_mean.0, bounds_mean.1
        ));
    }
    Ok(format!(
        "{} frames, mean {mean:.3} ms; {}",
        times.len(),
        spread(&mut gaps)
    ))
}

/// About 5 minutes of mode 1 at fixed readings; then the intervals between the frames' write
/// times, and the delay from the instance's `03 08` to its first frame.
fn timing_real(session: &Session) -> Result<String, String> {
    let readings = vec![("CPU Usage".to_owned(), Some(Exact::whole(42)))];
    let (values, unavailable) = override_args(&readings, 1, &[]);
    zbus::block_on(
        session
            .dev()
            .override_readings(values.clone(), unavailable.clone()),
    )
    .map_err(|e| format!("OverrideReadings: {e}"))?;
    zbus::block_on(session.main().set_mode(1)).map_err(|e| format!("SetMode: {e}"))?;
    let first = zbus::block_on(session.dev().override_readings(values, unavailable))
        .map_err(|e| format!("OverrideReadings: {e}"))?;
    let last = first + TIMING_TICKS;
    std::thread::sleep(TICK * u32::try_from(TIMING_TICKS + 2).expect("ticks") + FLUSHED_WITHIN);
    let lines: Vec<_> = recording_lines(None)?
        .into_iter()
        .filter(|r| (first..last).contains(&r.tick))
        .collect();
    let ticks: Vec<u64> = lines.iter().map(|r| r.tick).collect();
    if ticks != (first..last).collect::<Vec<_>>() {
        return Err(format!(
            "ticks {first}–{}: {} reports, not one each",
            last - 1,
            ticks.len()
        ));
    }
    let times: Vec<u64> = lines.iter().map(|r| r.ns).collect();
    let note = intervals(&times, MEAN_WITHIN)?;
    let start = recording_lines(None)?;
    let delay = match (start.first(), start.get(1)) {
        (Some(a), Some(b)) if message(a)? == Message::Startup => {
            format!("{:.2} ms", millis(b.ns - a.ns))
        }
        _ => "unknown: the recording doesn't start with 03 08 (rotated?)".to_owned(),
    };
    Ok(format!(
        "{note}; 03 08 to the first frame at the start: {delay}"
    ))
}

/// The engine's own loop on this PC, for as long as `tick` scales the real run.
fn timing_fake(tick: Duration) -> Result<String, String> {
    let ticks = (TIMING_TICKS * tick.as_micros() as u64 / TICK.as_micros() as u64).max(10);
    struct Times(Vec<Instant>);
    impl Outputs for Times {
        fn frame(&mut self, _: u64, _: Frame) {
            self.0.push(Instant::now());
        }
        fn requests(&mut self, _: Requests) {}
        fn status(&mut self, _: &Engine) {}
        fn notify(&mut self, _: &str) {}
        fn skipped(&mut self, _: u64, _: u64) {}
    }
    let snapshot = odc_sensors::Snapshot::new(|_| Reading::Value(Exact::whole(42)));
    let mut times = Times(Vec::new());
    let began = Instant::now();
    run_engine(
        Engine::new(Settings::default(), snapshot),
        &SystemTicker,
        &Slot::<Apply>::default(),
        &Slot::<Published>::default(),
        &Progress::new(began),
        &mut times,
        &AtomicBool::new(false),
        Some(ticks),
    );
    let ns: Vec<u64> = times
        .0
        .iter()
        .map(|t| u64::try_from(t.duration_since(began).as_nanos()).unwrap_or(u64::MAX))
        .collect();
    // A short run on fakes: the mean only within 1 ms.
    intervals(&ns, (99.0, 101.0)).map(|note| format!("the engine's own loop: {note}"))
}

/// The writes' and the snapshots' durations since the session began.
pub(crate) fn durations(session: &Session) -> Result<String, String> {
    let (writes, snapshots) =
        zbus::block_on(session.dev().durations()).map_err(|e| format!("Durations: {e}"))?;
    if writes.is_empty() || snapshots.is_empty() {
        return Err(format!(
            "{} writes and {} snapshots timed",
            writes.len(),
            snapshots.len()
        ));
    }
    let ms = |list: &[u64]| -> Vec<f64> { list.iter().map(|&us| us as f64 / 1000.0).collect() };
    Ok(format!(
        "{} writes: {}; {} snapshots: {}",
        writes.len(),
        spread(&mut ms(&writes)),
        snapshots.len(),
        spread(&mut ms(&snapshots))
    ))
}

/// The units a start must never wait for (owner, 2026-10-25): a login, a session, the desktop.
fn waits_for_a_login(unit: &str) -> bool {
    [
        "graphical.target",
        "display-manager.service",
        "systemd-logind.service",
        "systemd-user-sessions.service",
    ]
    .contains(&unit)
        || unit.starts_with("user@")
        || unit.starts_with("session-")
        || unit.starts_with("user-runtime-dir@")
}

fn systemctl(args: &[&str]) -> Result<String, String> {
    let out = Command::new("systemctl")
        .args(args)
        .output()
        .map_err(|e| format!("systemctl: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The start check (Phase 7 plan, Task 9; no reboot, owner 2026-10-25): enabled at boot, wanted
/// by `multi-user.target` and waiting for no login; and the instance's own start, `03 08` then
/// the saved mode's picture drawn from the readings it journalled.
fn start_real(found: &State) -> Result<String, String> {
    let enabled = systemctl(&["is-enabled", DEV_UNIT])?;
    if enabled != "enabled" {
        return Err(format!("{DEV_UNIT} is {enabled}, not enabled"));
    }
    let show = systemctl(&[
        "show",
        "--property=WantedBy,After,Requires,Wants,InvocationID",
        DEV_UNIT,
    ])?;
    let value = |key: &str| -> String {
        show.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .unwrap_or("")
            .to_owned()
    };
    if !value("WantedBy")
        .split(' ')
        .any(|u| u == "multi-user.target")
    {
        return Err(format!("{DEV_UNIT} isn't wanted by multi-user.target"));
    }
    for key in ["After", "Requires", "Wants"] {
        if let Some(unit) = value(key).split(' ').find(|u| waits_for_a_login(u)) {
            return Err(format!(
                "{DEV_UNIT} has {key}={unit}: it would wait for a login"
            ));
        }
    }
    let invocation = value("InvocationID");
    let out = Command::new("journalctl")
        .args([
            "--no-pager",
            "--output=cat",
            "--unit",
            DEV_UNIT,
            &format!("_SYSTEMD_INVOCATION_ID={invocation}"),
        ])
        .output()
        .map_err(|e| format!("journalctl: {e}"))?;
    let journal = String::from_utf8_lossy(&out.stdout).into_owned();
    if journal.trim().is_empty() {
        return Err(
            "the journal shows nothing of this instance: this account needs to read the system \
             journal (the wheel, adm or systemd-journal group)"
                .into(),
        );
    }
    let saved = (
        found.mode.ok_or("GetState gave no Mode")?,
        found.rotation.ok_or("GetState gave no Rotation")?,
        found
            .temperature_unit
            .is_some_and(|u| u.as_str() == "fahrenheit"),
    );
    let lines = first_reports(|| recording_lines(None), FLUSHED_WITHIN)?;
    check_start(&journal, &lines, saved).map(|note| {
        format!(
            "enabled, wanted by multi-user.target, waits for no login; {note} (drawn as the \
             settings are now)"
        )
    })
}

/// The instance's recording starts with `03 08`, then the saved mode's picture at home, drawn
/// from the readings its `first readings` journal line gives.
/// The recording once it holds the instance's first reports, `03 08` and a frame, or as it is
/// after `within`. The service writes a new recording at each start and flushes it once a
/// second, so a run started right after the service waits for its first flush.
fn first_reports(
    read: impl Fn() -> Result<Vec<odc_testkit::capture::Recorded>, String>,
    within: Duration,
) -> Result<Vec<odc_testkit::capture::Recorded>, String> {
    let deadline = Instant::now() + within;
    loop {
        let lines = read()?;
        if lines.len() >= 2 || Instant::now() >= deadline {
            return Ok(lines);
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn check_start(
    journal: &str,
    lines: &[odc_testkit::capture::Recorded],
    (mode, rotation, fahrenheit): (u32, u8, bool),
) -> Result<String, String> {
    let line = journal
        .lines()
        .find(|l| l.starts_with(FIRST_READINGS))
        .ok_or("no `first readings` line in the instance's journal")?;
    let readings = parse_first_readings(line).ok_or_else(|| format!("unreadable: {line}"))?;
    let (Some(a), Some(b)) = (lines.first(), lines.get(1)) else {
        return Err("the recording has fewer than two reports".into());
    };
    if message(a)? != Message::Startup {
        return Err("the recording doesn't start with 03 08 (it rotated since the start?)".into());
    }
    let Message::Frame(frame) = message(b)? else {
        return Err("the second report isn't a frame".into());
    };
    let mut values = Values::new();
    for (metric, reading) in &readings {
        values.set(
            *metric,
            match reading {
                Reading::Value(exact) => Some(*exact),
                Reading::Unavailable(_) => None,
            },
        );
    }
    let mode = u16::try_from(mode).map_err(|_| format!("mode {mode}"))?;
    let unit = if fahrenheit {
        RenderUnit::Fahrenheit
    } else {
        RenderUnit::Celsius
    };
    let render = RenderMode::new(mode).ok_or_else(|| format!("no mode {mode}"))?;
    let p = picture(render, &values, unit)
        .ok_or_else(|| format!("mode {mode} has no picture of values"))?;
    let want = Marquee::new(p)
        .tick()
        .rotated(odc_protocol::Rotation::from_setting(rotation).ok_or("a rotation over 3")?);
    if frame != want {
        return Err(format!(
            "the first frame isn't mode {mode}'s picture, rotation {rotation}, of the journalled \
             readings ({line})"
        ));
    }
    let shown: Vec<&str> = readings
        .iter()
        .filter(|(m, _)| odc_render::mode_info(render).metrics.contains(m))
        .map(|(m, _)| m.spec_name())
        .collect();
    Ok(format!(
        "03 08, then mode {mode}'s picture of its first readings ({})",
        shown.join(", ")
    ))
}

/// The start check on a made-up instance: its journal names a fake chip, its recording is
/// `03 08` and mode 1's `42%` as the oracle drew it.
fn start_fake() -> Result<String, String> {
    let file = load_mode(1);
    let case = file
        .cases
        .iter()
        .find(|c| {
            c.rotation.setting() == 0
                && c.readings == [("CPU Usage".to_owned(), Some(Exact::whole(42)))]
        })
        .ok_or("mode-001.txt has no upright 42% case")?;
    let Kind::Static(picture42) = &case.kind else {
        return Err("mode 1's 42% scrolls?".into());
    };
    let frame = picture42.to_frame().ok_or("spectrum pixels")?;
    let readings: Vec<String> = Metric::ALL
        .iter()
        .map(|&m| {
            let value = if m == Metric::CpuUsage {
                42
            } else {
                10 + m as i64
            };
            format!("{} {value}/1", m.spec_name())
        })
        .collect();
    let journal = format!(
        "CPU Temperature: fakechip temp1_input (Package), /sys/devices/platform/fakechip.0/temp1_input\n\
         {FIRST_READINGS}{}\nstarted, with the dev interface\n",
        readings.join(", ")
    );
    let hex = |bytes: &[u8]| -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() };
    let recording = format!(
        "1000 0 out 64 {}\n7000000 0 out 64 {}\n",
        hex(startup_report().as_bytes()),
        hex(encode_frame(&frame).as_bytes())
    );
    check_start(&journal, &recording_lines(Some(&recording))?, (1, 0, false))
        .map(|note| format!("on a made-up journal and recording: {note}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plays::other_gpu;
    use std::cell::Cell;

    // A run started within a second of the service waits for the recording's first flush, and
    // gives up after the flush interval with what's there.
    #[test]
    fn the_readings_check_passes_in_process_and_notices_a_wrong_picture() {
        let note = readings_fake().expect("the in-process check passes");
        assert!(note.contains("exact fractions"), "{note}");
        // The picture of other readings is another frame: the comparison is a real one.
        let set = readings_set();
        let (values, _) = override_args(&set, 4, &[]);
        let mut other = values.clone();
        other.insert("CPU Usage".to_owned(), (43, 1));
        other.insert("CPU Temperature".to_owned(), (45, 1));
        for mode in READINGS_MODES {
            assert_ne!(
                readings_frame(mode, &values).expect("a picture"),
                readings_frame(mode, &other).expect("a picture"),
                "mode {mode}"
            );
        }
        let mut zero = values;
        zero.insert("CPU Usage".to_owned(), (1, 0));
        assert!(readings_frame(4, &zero).is_err(), "a denominator of 0");
    }

    #[test]
    fn the_start_check_waits_for_the_first_flush() {
        let report: String = startup_report()
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let two = format!("1000 0 out 64 {report}\n7000000 0 out 64 {report}\n");
        let reads = Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            recording_lines(Some(if reads.get() < 3 { "" } else { &two }))
        };
        let lines = first_reports(read, Duration::from_secs(5)).expect("readable");
        assert_eq!((lines.len(), reads.get()), (2, 3));
        let began = Instant::now();
        let empty = first_reports(|| recording_lines(Some("")), Duration::from_millis(250))
            .expect("readable");
        assert!(empty.is_empty());
        assert!(began.elapsed() >= Duration::from_millis(250));
    }

    // Owner, 2026-11-04: S25 runs on the real service with two GPUs or more, whether or not one
    // is chosen, and in process, where it passes, with one.
    #[test]
    fn s25_runs_real_only_with_a_second_gpu() {
        for gpus in [0, 1] {
            assert_eq!(real_or_why("S25", gpus, true), Err("this PC has one GPU"));
        }
        for gpus in [2, 3] {
            assert_eq!(real_or_why("S25", gpus, true), Ok(()));
        }
        assert_eq!(real_or_why("S24", 1, true), Ok(()));
    }

    #[test]
    fn the_other_gpu_is_the_first_one_not_read_now() {
        let gpus = ["0000:0a:00.0".to_owned(), "0000:00:02.0".to_owned()];
        // Automatic reads the first; two switches come back to it.
        let other = other_gpu(&gpus, Some("0000:0a:00.0"));
        assert_eq!(other, Some("0000:00:02.0"));
        assert_eq!(other_gpu(&gpus, other), Some("0000:0a:00.0"));
        assert_eq!(other_gpu(&gpus[..1], Some("0000:0a:00.0")), None);
    }
}
