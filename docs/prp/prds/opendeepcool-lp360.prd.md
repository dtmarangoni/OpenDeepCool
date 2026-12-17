# OpenDeepCool — DeepCool LP360 display app for Arch Linux

## Problem Statement

The owner moved this PC from Windows to Omarchy (Arch Linux), and the 14×14 dot-matrix display on the DeepCool LP360's pump has shown nothing since. DeepCool's control software, DeepCreative, runs only on Windows 10/11, and the existing Linux tools cover a small part of what DeepCreative draws on the LP360. The display sits idle, and the owner has no at-a-glance view of temperatures and load. There is no Windows to fall back on: no dual boot and no spare drive.

## Evidence

- The display is blank under Omarchy (owner's report, 2026-10-22).
- Linux sees the cooler: USB HID device `3633:000c` "DeepCool LP-Series" (lsusb and sysfs, 2026-10-21).
- DeepCool supports Windows 10/11 only. Sources: the LP240/LP360 manual (p. 18, "Download") and DeepCool's download page (DeepCreative 1.2.14, released 2026-09-28).
- Existing Linux projects cover only part of DeepCreative's LP360 features: numbers for CPU/GPU usage, temperature and power; custom patterns; video playback. None has Music Mode, emoji animations, Temperature/Power Guardian or the display settings. See [Research Summary](#research-summary).
- DeepCreative's LP360 page, read from the app's own UI code, offers five modes with sub-options plus several device settings. Four of the modes (Load, Temperature, Power, Music) and the device settings are the parity target (see [Core Capabilities](#core-capabilities-moscow)); the fifth, Creative Mode, isn't part of OpenDeepCool (owner, 2026-10-25).

## Proposed Solution

Build OpenDeepCool in Rust, in two parts:

- **A background service** that starts at boot as a system service, before anyone logs in and the same for every user, and keeps the LP360 showing the configured mode with live data. It finds the PC's sensors itself, so it works on any PC with an LP360 (owner, 2026-10-23).
- **A GTK4 settings app** that follows the active Omarchy theme live, uses its own default theme where there is none, and offers every LP360 mode, option and effect OpenDeepCool takes from DeepCreative 1.2.14.

OpenDeepCool covers only the DeepCool cooler's display (owner, 2026-10-23; the cooler's fans and pump left on 2026-11-18). It reads the CPU, GPU and RAM only for the values the display shows, and controls no other hardware. Users who want to monitor or control the rest of the PC use dedicated software, as OpenRGB handles lighting.

What each mode draws comes from DeepCreative itself:

- its readable UI code;
- running the real app under Wine on this PC, connected to the real cooler, and recording exactly what it sends over USB;
- the owner confirming each mode on the physical display.

The alternatives are worse. A Windows VM or dual boot isn't available, and a VM would show fake sensor readings anyway. Forking an existing Linux tool would give only the frame format and simple number modes, and would bring that project's GPL license with it.

## Key Hypothesis

We believe a Rust boot service plus a GTK4 app, themed by Omarchy where there is an Omarchy theme, that reproduces DeepCreative's LP360 modes, options and effects will fully replace DeepCreative for the owner.

We'll know we're right when two things are true:

- every item on the parity checklist (built from DeepCreative 1.2.14, checked by the owner in Phase 3) is met: each row marked `test` passes the unattended tests, every case in-process, and one example of each mode and test type on the real LP360 (owner, 2026-10-26); each row marked `replaced` points at rows that pass, and `device` rows record the cooler's own behaviour (owner, 2026-10-27);
- after a cold boot, the display goes back to the configured mode with no action from the owner.

## What We're NOT Building

- **Anything about the cooler's fans and pump** (owner, 2026-11-18): no reading, no pickers, no speed control. They left the product, and the facts on how to measure and show them are kept in `docs/spec/fans-and-pump.md` for a later version. The product never writes a fan or power setting (AGENTS.md, rule 8).
- **Creative Mode.** DeepCreative's Creative Mode (drawing 14×14 images in an editor, saving, importing and exporting them, and showing them as modes 100 and 100 + n) isn't part of OpenDeepCool, in any version (owner, 2026-10-25).
- **Temperature and Power warnings in v1.** Temperature and Power (DeepCreative's Temperature Guardian and Power Guardian) only show values, as DeepCreative does; the spec found no thresholds, alarms or blinking. Warnings at temperatures or power levels that really can damage hardware may come after v1, once those limits are researched (owner, 2026-10-24).
- **Hidden display settings and unused device reports in v1.** DeepCreative 1.2.14 stores `screenBrightness`, `screenStatus`, `noLoadScreen`, `rgbOptical` and `gyroStatus` for the LP360, but its LP page has no control for them, and Phase 1 saw no USB message for them. The LP360 also declares HID reports that DeepCreative never sent in Phase 1 ([LP360 notes](../../hardware/deepcool-lp360.md)). Supporting them may come after v1 (owner decision, 2026-10-22). It would first need research into what each one does; until then OpenDeepCool never sends them.
- **ARGB lighting.** The LP360's lighting cable plugs into the motherboard's 5V ARGB header (manual p. 16). OpenRGB, already installed, handles it.
- **Other DeepCool devices, other distributions or other operating systems.** OpenDeepCool supports only the LP360, on Arch Linux and on the Arch-based distributions that use Arch's packages and systemd (owner, 2026-10-23 and 2026-11-17): any desktop works, Omarchy's among them. Distributions without systemd are out of scope for now and planned for a future version (owner, 2026-11-17): the Arch-based ones that use another init system, which the Arch wiki lists among the derivatives and their own sites describe: Artix (OpenRC, runit, s6 or dinit) and Obarun (66, its own service manager), and Parabola, whose news mentions OpenRC. Its sensors aren't tied to the owner's PC (owner, 2026-10-23): it finds the CPU and GPU sensors of any PC. Only the owner's PC is tested on real hardware; the rules for other drivers are tested against fake sysfs trees built from their kernel documentation.
- **Other DeepCool water coolers in v1.** They may come after v1 (owner, 2026-10-24). Their tests will run against fakes, like any hardware the owner's PC doesn't have.
- **Following other desktops' themes in v1.** On a desktop other than Omarchy, the app uses OpenDeepCool's own default theme. Discovering other desktops' themes (for example Plasma, Pop!_OS, Ubuntu, and Hyprland setups such as HyDE, Caelestia or ML4W), and a setting that points the app at a theme's files, may come after v1 (owner, 2026-10-23).
- **Monitoring or controlling any hardware other than the cooler** (owner, 2026-10-23).
  - OpenDeepCool reads the CPU, GPU and RAM only for the values the display shows: usage, temperature, power and Memory Load. It shows no other readings, such as clocks or voltages.
  - It never changes a CPU, GPU or power setting, and sets no power limits.
  - Users who want that use dedicated software, as OpenRGB handles lighting.
  - The one GPU setting chooses which GPU feeds the display, and appears only when the PC has more than one.
- **DeepCreative features outside the LP360 page:** the fan-control page, firmware updates, online auto-update, screen casting and LCD-device features.
- **Compatibility with DeepCreative's import/export file format, and a user-facing command-line tool.** Owner decision.
- **Any DeepCool code, installer files or raw USB captures in the repository.** The repository is public.

## Success Metrics

| Metric | Target | How Measured |
|---|---|---|
| Parity with DeepCreative | 100% of parity-checklist items met: every `test` row passes, and every `replaced` row points at rows that pass | Every item is checked against the expected frames, which match DeepCreative's captures the owner checked in Phase 3: every case in the in-process tests, and one example of each mode and test type in the unattended run on the real LP360 (owner, 2026-10-26) |
| Starts with the system | Configured mode is on the display from boot, with no action and before anyone logs in | Not tested by booting. An unattended start check reads the running service's own start: its first written frame, after `03 08`, is the saved mode's picture, and the unit is enabled for `multi-user.target` with nothing tied to a login. No reboot (owner, 2026-10-25: no boot testing) |
| Correct values | Displayed values match the system's own readings within each metric's resolution | Integration and e2e tests compare rendered values with the sensor sources and with `sensors` |
| Same timing as DeepCreative | Refresh interval and animation timing per mode match DeepCreative | Compare frame timestamps against the Wine capture: from Phase 7, the real-cooler run's timing check, with the mean interval within the capture's 99.98–100.06 ms and no frame dropped or doubled (owner, 2026-10-27) |
| Tested | Unit, integration and e2e tests for each phase, where applicable | Test suites run locally and in CI; e2e on the real device, unattended |
| Resource use | No target (the owner set none). Phase 7 baseline, the dev service in mode 4 for 10 minutes on the development PC, 2026-11-04: mean CPU 0.21 % of one core, peak RSS 5.4 MiB; frame writes p50 4.3 ms, p99 8.2 ms, max 9.0 ms; snapshots p50 0.8 ms, p99 2.1 ms, max 2.8 ms | `cargo run -p odc-e2e -- --only baseline`, at each phase's end |

## Open Questions

- [x] Does DeepCreative 1.2.14 run under Wine, and can it reach the LP360 over USB through Wine? **Yes** (Phase 1 report, 2026-10-22). It needs Wine Mono and its sensor helper in console mode.
- [x] Which USB messages does DeepCreative send for the LP page's features besides "draw a 14×14 frame"? **Only the start-up command `03 08`** (2026-10-23): across all 8 captured app starts (106,075 messages), every message is output report 16, either `03 08` once at start-up or a frame. Rotation is drawn by the PC. What `03 08` means is unverified; OpenDeepCool sends it exactly as DeepCreative does ([protocol spec](../../spec/protocol.md)).
- [x] Is each pixel only on/off? **Yes**: a frame carries one bit per pixel (Phase 1 report). Brightness levels and colour are after v1, with the hidden settings.
- [ ] *After v1 (owner decision, 2026-10-22):* what the hidden settings `screenBrightness`, `screenStatus`, `noLoadScreen`, `rgbOptical` and `gyroStatus` do, and what the device reports DeepCreative doesn't use are for.
- [x] Which signal tells a dedicated GPU from an integrated one, for each GPU driver? **Answered** in the Phase 6 plan, from each driver's documentation (read 2026-10-24): amdgpu's `AMDGPU_IDS_FLAGS_FUSION`, xe's `DRM_XE_QUERY_CONFIG_FLAG_HAS_VRAM`, i915's device-local memory region, and CUDA's `CU_DEVICE_ATTRIBUTE_INTEGRATED` for NVIDIA, asked by a short-lived helper. A driver with no signal, such as nouveau, ranks as unknown (owner, 2026-10-27; solution review P6-07). Recorded at the overview review's cross-check (2026-10-27).
- [x] Can the audio helper take only the sound tagged as music, PipeWire streams whose `media.role` is Music, and do common players and browsers tag their streams? **Answered** (2026-11-05, Phase 9 Task 0, `docs/research/phase9-music-tags.md`): it can, with PipeWire's own tools, but of six players only Spotify tags its sound as music. The owner keeps the default output's monitor, as DeepCreative captures its default output on Windows (Decisions Log: Audio source).
- [x] Theme: should the app install an Omarchy template in each user's `~/.config/omarchy/themed/`? **No** (2026-10-23): it reads the current theme's `colors.toml` directly, so nothing is installed per user, and uses its own default theme elsewhere (owner's theme requirements, Technical Approach → Theme).
- [x] Which metrics does each mode use? For example, does Power Guardian use CPU power, and is CPU clock used anywhere? **Answered** (2026-10-23): `display.md` and `music.md` map every mode. Power Guardian shows CPU Power and Gpu power; no mode shows the CPU clock, so OpenDeepCool doesn't read it.
- [x] Music Mode: how does DeepCreative turn audio into the spectrum? **Not copied** (owner decision, 2026-10-22). Under Wine its 14 columns cover only about 5–160 Hz; OpenDeepCool imitates Winamp's classic analyser over the whole audible range and keeps DeepCreative's layout ([display and music specs](../../spec/)).
- [x] What should the display show when the service is stopped or the PC is idle? **Answered** (owner, 2026-10-23): when the service stops, it just stops sending, and the cooler goes blank on its own after about 10 s (parity checklist P8); no extra message is sent. While the PC is idle, the display keeps showing live values, as DeepCreative does.
- [x] If Wine fails, can the main-process V8 bytecode (Electron 23.3.13) be decompiled? **Not needed** (2026-10-23): Wine worked (Phase 1), and watching DeepCreative's output with chosen inputs answered every Phase 3 question.
- [x] **When does an automatic scroll go back to static?** **Answered** (owner, 2026-10-24): the text keeps moving until it reaches its home position, where it sits as in the static layout, and stops there; if a value reaches 100 again before that, only the digits change and it keeps moving. The position is never reset ([display spec](../../spec/display.md#values)). The expected frames were regenerated with these rules on 2026-10-24 ([frames](../../spec/frames/README.md)).
- [x] **Centring with an odd number of spare columns?** **Answered** (owner, 2026-10-24): the spare columns are shared evenly and the extra one goes on the left; `7%` has 3 blank columns on the left and 2 on the right ([display spec](../../spec/display.md#static-layout-usage-and-temperature-in-c)).
- [x] **Movement edge cases?** **Answered** (owner, 2026-10-24): a rotation change resets the picture like a mode switch; in a two-value mode the longer value's first digit stays put and the shorter one stays aligned to its right end; a strip still at home stops at once; negative, not-a-number and infinite readings are drawn as dashes ([display spec](../../spec/display.md#test-scenarios-opendeepcool)).
- [x] **More movement edge cases?** **Answered** (owner, 2026-10-24): choosing what's already set changes nothing; a unit change in a mode without a temperature changes nothing on the cooler and is only saved; choosing another GPU resets like a mode switch. The app gets a Refresh button that takes fresh readings and restarts the picture from home ([display spec](../../spec/display.md#test-scenarios-opendeepcool)).
- [x] How does the display service read CPU power? `energy_uj` became root-only after a reboot on 2026-10-22, and no rule was found that had made it readable before. **Answered** in the Phase 6 plan (the owner's sensor decisions of 2026-10-24): a udev rule gives group `opendeepcool` read access to the package zones' `energy_uj`, so only the display service's account can read it (Phase 6 Task 6; [sensors spec](../../spec/sensors.md#cpu-power), parity checklist S4). Phase 6 confirms it on the owner's PC. Recorded at the overview review's cross-check (2026-10-27).
- [x] **Release stages** (owner, 2026-10-27: an alpha and a beta come before `v1.0.0`)? **Answered** at the Phase 11 review's cross-check (owner, 2026-10-27):
  - the alpha, for the owner's PC, and then the beta are GitHub pre-releases, installed the GitHub way;
  - each stage lasts one month, and ends only once every open bug is fixed with its test;
  - `v1.0.0` then comes out on GitHub and, for the first time, on the AUR;
  - versions are `1.0.0-alpha.N`, `1.0.0-beta.N` and `1.0.0`. **Superseded (owner, 2026-11-11):** `0.1.z` for the alpha, `0.9.z` for the beta, and `1.0.0` the first release (Decisions Log, Version numbers);
  - the releases are a phase of their own, [Phase 13](#phase-details) (Phase 12 until 2026-11-25).
- [x] Where does the work of the owner's UI review sit? **Phase 11a** (owner, 2026-11-18: "create an official phase + plan"), between Phases 11 and 12 so that Releases keeps its number. Its [plan](../plans/phase-11a-settings-app-ui-review.plan.md) lists the owner's items and decisions. Still to confirm there (Risks and Decisions): who does which task, the floating window, where the theme choice lives, and what "use system theme" reads. **Note (2026-11-25):** Releases is Phase 13 since the owner's deep review became Phase 12 (Decisions Log, Deep review before the releases).

---

## Users & Context

**Primary User**

- **Who**: The owner, an Omarchy desktop user with a DeepCool LP360, and any other user of Arch or an Arch-based distribution who has one. Hardware details are in `docs/local/machine.md` (local only). Moved from Windows and has no Windows available.
- **Current behavior**: The LP360 display stays blank. Temperatures get checked with other tools, if at all.
- **Trigger**: The PC boots, or the owner wants a different mode or animation on the display.
- **Success state**: From boot, the display shows the mode configured in the app, with live values. Examples: CPU, GPU or CPU/GPU; temperature or usage %. Changing it takes a few clicks in an app that matches the Omarchy theme where there is one, and has its own theme elsewhere.

**Job to Be Done**

When my PC boots into Omarchy, I want the LP360 to show live stats and animations the way it did on Windows, and to switch modes from an app that matches my theme, so I can watch my system at a glance without Windows.

**Non-Users**

These can't be tested here, so the project doesn't target them: owners of other hardware or other DeepCool devices, users of other distributions, Windows and macOS users. The repository is public, but support covers this machine only.

---

## Solution Detail

### Core Capabilities (MoSCoW)

| Priority | Capability | Rationale |
|---|---|---|
| Must | Starts at boot and shows the configured mode with live data, before anyone logs in and for every user | Owner requirement: keeps working after every restart; a system service: owner, 2026-10-23 |
| Must | Talks to the LP360 over USB without root | The service runs as its own unprivileged system user |
| Must | Works on any PC: finds the sensors behind the display's values itself | Owner, 2026-10-23 |
| Must | Load Mode: Combined and Separate display with CPU usage, GPU usage and RAM used | DeepCreative LP360 options; the owner's MVP |
| Must | Temperature and Power (DeepCreative's Temperature Guardian and Power Guardian) | DeepCreative LP360 modes |
| Must | Music Mode: emoji animation + spectrum, temperature + spectrum, usage + spectrum | DeepCreative LP360 modes |
| Must | Music spectrum with peak dots (on by default, can be switched off), bar fall and peak fall set by sliders with Winamp's five stops | Owner, 2026-10-25, after a preview page |
| Must | Music → Dancer (mode 23): a stick figure that dances to the music on the whole grid and stands still in silence (OpenDeepCool's own) | Owner, 2026-10-25: requested, then approved on a preview page |
| Must | One configuration screen in the app for every setting except the mode (the temperature unit sits on it, after Rotation: Phase 11a Task 7) | Owner, 2026-10-25 |
| Must | Static while the values fit (99 or less), scrolling by itself while one is 100 or more, in every mode; no layout setting | Owner, 2026-10-24; DeepCreative fixes the layout per mode and always scrolls °F and power |
| Must | Every value drawn in full, never capped: a value too long for the static layout scrolls automatically (in Music Mode only the value area). Every value capped at 9999 everywhere: a reading of 10 000 or more is shown as `9999` (owner, 2026-10-25) | Owner, 2026-10-24; DeepCreative's caps are its own rules, not the hardware's |
| Must | Display settings: Rotate Screen (one button, four quarter turns clockwise) and the global temperature unit (°C/°F) | What the spec found on DeepCreative's LP page and in its global settings ([settings spec](../../spec/settings.md)). Hidden settings such as brightness come after v1 |
| Must | Refresh button in the app: fresh readings at once, and the display restarts from its home position | Owner, 2026-10-24 |
| Must | GPU choice: a dedicated GPU before an integrated one; a dropdown only when the PC has more than one GPU, starting on Automatic, which reads the dedicated GPU first; the choice kept across reboots until a GPU is added or removed | Owner, 2026-10-23 and 2026-11-04 |
| Must | GTK4 settings app that follows the current Omarchy theme, including live theme changes, and uses its own default theme where it finds none | Owner requirement; default theme and other desktops: owner, 2026-10-23 |
| Could | Follow other desktops' themes, discovered automatically or from a theme folder the user sets, after v1 | Owner, 2026-10-23 |
| Must | Settings kept across reboots, one set for the whole PC | Owner requirement; the same for every user: owner, 2026-10-23 |
| Must | Clean install and uninstall, with every installed piece documented | Owner requirement |
| Must | Unit, integration and e2e tests for each phase, where applicable | Owner requirement |
| Must | Live preview of the 14×14 display in the app, showing what the cooler shows | Mode choice works without looking at the pump; the app's design is built around it (2026-10-25) |
| Should | CI build and test on GitHub | Keeps the public repo's main branch passing |
| Could | Guardian warnings at temperatures or power levels that can damage hardware, after v1 | Owner, 2026-10-24: research the real limits first |
| Could | Hidden display settings (brightness, screen on/off, no-load screen, `rgbOptical`, gyro) and the device reports DeepCreative doesn't use, after v1 | Owner: possible later (2026-10-22) |
| Won't | Lighting, other devices, monitoring or control of any hardware other than the cooler, DeepCreative file compatibility, user-facing CLI | See [What We're NOT Building](#what-were-not-building) |

### MVP Scope

After a reboot, with no action from the owner, the LP360 shows the configured Load Mode layout with live values. The layout is one of CPU, GPU or CPU/GPU, showing temperature or usage %. It is drawn the way DeepCreative draws it. At this stage the configuration can be a settings file; the settings app arrives in Phase 10.

### User Flow

1. The PC boots and the OpenDeepCool system service starts, before anyone logs in. It reads the saved settings, opens the LP360 and draws the configured mode at each refresh interval.
2. When someone logs in, their session's audio helper starts. While a Music mode is shown, it feeds the active session's sound to the service; in other modes no sound is taken. Until someone logs in, Music shows silence.
3. To change the mode, any user at the PC opens OpenDeepCool from the launcher, picks a mode and options, which apply at once, with a live preview of the cooler. The service switches right away and saves the choice for the whole PC.

---

## Technical Approach

**Feasibility**: HIGH for USB communication, sensors, autostart and theming. Exact parity of every mode was MEDIUM until the Wine spike (Phase 1) proved that DeepCreative's output can be recorded, and the spec (Phase 3) defined every mode.

**Architecture Notes**

- **Rust workspace**, split by concern (the crates as built, with what each holds, are in AGENTS.md's Repository layout):
  - protocol: frame encoding and checksum (pure code)
  - sensors
  - renderers: mode → 14×14 frames (pure code)
  - service: device I/O, sensor reading, scheduling and IPC, each in its own thread (owner, 2026-10-26)
  - GTK4 settings app

  The pure parts can be unit-tested without hardware.
- **Device**: hidraw, by direct writes to the cooler's `/dev/hidraw` node, found by its USB ID in sysfs (the Phase 5 plan chose them over the `hidapi` crate, which would add a native library and a second way of finding the device). The community projects document this "draw frame" message:
  - a 64-byte report with report ID `16`
  - header `104 1 5 29 1`
  - 28 pixel bytes: 14 columns × 2, odd rows then even rows, 7 bits each
  - checksum = sum of bytes 1–33 mod 256
  - terminator `22`

  Phase 1 confirmed it on the real cooler, and the [protocol spec](../../spec/protocol.md) defines it; the only other message is the start-up command `03 08`.
- **Access without root**: a udev rule gives the display service's own group access to `3633:000c`. The display service never runs as root (Service model).
- **Sensors**, on any PC (owner, 2026-10-23; the rules per driver are in [sensors.md](../../spec/sensors.md#driver-rules)):
  - CPU temperature: the CPU's hwmon driver (`coretemp` on Intel, `k10temp` on AMD)
  - CPU usage: `/proc/stat`
  - CPU power: the powercap RAPL package energy counter (`energy_uj`). It's root-only, so a udev rule lets only the display service's group read it (owner, 2026-10-24; Phase 6 Task 6)
  - GPU temperature, usage and power: the chosen GPU's driver. `amdgpu` through hwmon and its DRM busy-percent file; NVIDIA through NVML, because its driver has no hwmon; other drivers where their documentation gives the reading
  - RAM: `/proc/meminfo`

  Nothing else is read: these are the display's seven values (owner, 2026-10-23; the cooler's two speeds, read until then, left with the fans and pump, owner, 2026-11-18).

  Look devices up by name or driver, never by hwmon/DRM index, because indexes change between boots.
- **Sensor architecture: ports and adapters** (owner, 2026-10-22). The display logic never touches files or drivers, so a driver change or new hardware means a new rule row, not new display code.
  - **Display logic** (modes, renderers, scheduler) asks for one set of readings per second and sends frames. It depends only on two ports: a readings port and a display port.
  - **Exact numbers** (owner, 2026-10-26): every reading keeps its source's whole-number units (jiffies, kB, millidegrees, µW, mW, µJ over µs), and every number drawn is computed from them in integer arithmetic and rounded to the nearest whole number, halves up, whatever the measurement. No floating point lies between a sensor and a digit ([display.md](../../spec/display.md#values)).
  - **Sensor registry:** scans hwmon, DRM, powercap and `/proc`, matches the driver rules, and binds one source per metric. It finds devices by name or driver on every scan and rescans when a read fails. A metric without a source is looked for again every 5 s for the first two minutes after start-up or a wake-up, then every 60 s, so a driver that loads late is found without a restart (owner, 2026-10-27; solution review P6-04).
    - A metric with no matching source is reported as unavailable and logged, never drawn as a wrong number.
    - **Diagnostics** (owner, 2026-10-24, instead of a separate `doctor` command, since v1 has no command line): the service writes which source each metric is bound to into the journal at start and at every rebind, and a D-Bus method returns the same list (readable with `busctl`).
  - **Adapters**, each small and tested against fake sysfs trees:
    - one generic hwmon adapter for every hwmon driver (the kernel standardises hwmon file names: docs.kernel.org, hwmon sysfs interface);
    - procfs (CPU usage, memory);
    - powercap (CPU power);
    - DRM (GPU busy percentage);
    - on the display side, the LP360 hidraw adapter and a fake device.
  - **Driver rules** are data, built into the program, with no user override file. They cover the common drivers, each taken from its kernel documentation ([sensors.md](../../spec/sensors.md#driver-rules)). The kernel standardises file names but not which input means what, so a rule names a driver and its label. A driver without a rule leaves its metric unavailable.
  - **GPU choice:** the registry lists the PC's GPUs, ranks a dedicated GPU before an integrated one, and binds the chosen one ([sensors.md](../../spec/sensors.md#gpu-choice)).
  - **Writes:** only the LP360 is written, through the display port. Every other device is read-only: OpenDeepCool never changes a CPU, GPU or power setting (owner, 2026-10-23).
- **Service model** (owner, 2026-10-23: the hardware doesn't depend on who logs in, setting OpenDeepCool up for each user would be bad, and it must follow best security practice):
  - **Display service:** a systemd **system** service that starts at boot, before anyone logs in.
    - It runs as a dedicated unprivileged system user, never as root, sandboxed by systemd: for example a read-only system (`ProtectSystem=strict`), no access to home folders (`ProtectHome=`), `NoNewPrivileges=`, no capabilities, and a closed device policy that allows only the LP360's hidraw node and the GPU devices it reads. The Phase 11 plan sets the exact settings.
    - `ProtectKernelTunables=` makes `/sys` read-only for the service (systemd.exec), so it can't change any hardware setting, even by mistake.
    - That leaves it fewer rights than any user account. A user service would run with all the rights of whoever logged in.
    - Each job runs in its own thread (owner, 2026-10-26): the 100 ms tick, which never waits for I/O; the cooler's writer; the sensor reader; D-Bus; and from Phase 9 the audio reader. A USB write that stalls (the kernel allows up to 5 s) or a slow sensor never delays a frame.
    - systemd supervises it: any panic ends the whole process; a watchdog restarts it when the tick, the cooler's writer, the sensor reader or the D-Bus side stops making progress; restarts back off but never give up. The D-Bus side's own calls, polkit's checks among them, end at a 5 s limit, so a polkit that doesn't answer gets a call refused, and only a D-Bus side that stops ends in a restart. A lost bus connection, an outside event rather than a bug, ends the service with an error line and a failure exit, which systemd restarts too, with no core dump (owner, 2026-12-04; Phase 12 plan D14). It reconnects by itself when the USB device disappears and comes back.
    - **Back from standby** (owner, 2026-10-26): the monitor may turn off for inactivity and the PC may sleep; when it comes back, OpenDeepCool is back with no action. After every wake-up (logind's `PrepareForSleep(false)`), the service starts a new conversation with the cooler, `03 08` before the next frame, and starts its interval readings over. The monitor turning off or the screen locking changes nothing: the cooler keeps showing live values.
  - **Audio helper:** audio belongs to each user's session. A small systemd user unit captures the session's audio and passes it to the display service, **only while a Music mode is shown** (owner, 2026-10-26). It's enabled for every user when OpenDeepCool is turned on, with the settings app's Start at boot switch or `systemctl --global enable` (see Packaging).
    - The service accepts sound only from the active local session. The PC has one user at a time on its one seat, so there's no handling for simultaneous users (owner, 2026-10-26).
    - The helper waits for events (the service wanting sound, the service starting, the active session changing) instead of polling.
    - It doesn't run for system accounts.
    - Nobody sets it up by hand.
- **Music Mode**: while a Music mode is shown, and only then (owner, 2026-10-26), the audio helper captures the monitor of the default audio output through PipeWire. It takes everything the PC plays there, not only the sound tagged as music, as DeepCreative takes its default output's loopback on Windows (owner, 2026-11-05, after the Phase 9 research; Open Questions). The FFT runs in the service's engine, with `odc-render`'s analysis (the `realfft` crate), so every rule that decides a pixel stays in one pure crate, which the app's tiles draw with too (Phase 9 plan); the helper only hands over the sound. The spectrum imitates Winamp's classic analyser: its bands span the whole audible range (user reports on the Winamp forums: tones up to about 15 kHz still show at its right edge), here across 14 columns. The owner chose its behaviour on 2026-10-25 from a preview page: bars and peak dots that fall with Winamp's falloff stops and defaults (moderate bars, 0.6 s; slow peaks), both adjustable, and peaks that can be switched off ([music spec](../../spec/music.md#opendeepcools-spectrum-precisely)); the tests check it automatically. The bars' size and position follow DeepCreative's layout.
- **Settings app ↔ service**: the D-Bus system bus (owner, 2026-10-24), through the pure-Rust `zbus` crate. Before the app exists (Phases 7–9), settings are changed with the generic `busctl` tool, so OpenDeepCool needs no command line of its own. polkit identifies the caller by its bus name (`system-bus-name` subject).
  - **Only the user at the PC uses OpenDeepCool** (owner, 2026-10-26, replacing the read-only access of 2026-10-23). The user of the active local session reads the state, sees the preview and changes settings without a password. A remote or inactive session can do nothing: polkit refuses it every read, watch and change (`allow_active` only). Nothing is broadcast: the service has no readable D-Bus properties, and its state changes and frames go as signals addressed to each authorized watcher alone, re-checked every second (Phase 7 and Phase 10 plans).
  - One user at a time (owner, 2026-10-26): OpenDeepCool is for a PC with one seat, used by one person at a time. Only the active user needs access to the cooler, and nothing is designed for simultaneous users.
  - Settings live in the service's state directory: one set for the whole PC.
  - Every argument is checked against the service's own state: a mode from its table, a rotation from 0 to 3, a known unit, and a GPU from the list the service found itself. Strings have length limits, and no file path is ever built from a caller's string (owner, 2026-10-26).
  - The contract is one committed document, `docs/spec/dbus.md`, which a layer-3 test checks against the running service. It's frozen at `v1.0.0`; after that, any change, an addition included, gets a new interface, `…OpenDeepCool2` (owner, 2026-10-27; solution review P4-04; any change since 2026-12-16, Phase 13 plan D10).
- **Theme** (owner, 2026-10-23: follow the current system theme; work on other desktops; no per-user setup):
  - **Omarchy:** the app takes its colours from the current theme's `~/.local/state/omarchy/current/theme/colors.toml`, which holds the semantic colours and the light/dark `mode`. It installs no template, so nothing goes into users' home folders.
  - **Live changes:** a theme switch builds the new theme in a staging folder, then moves it over `current/theme` (Omarchy's `omarchy-theme-set` script, read 2026-10-23). So the app watches the `current` folder, not a single file, and reloads its colours when the theme folder is replaced. Re-read on 2026-10-27: `current/` itself is a plain folder that stays; the script deletes `current/theme` and moves the new one in (solution review P10-06).
  - **Opacity and blur** (owner, 2026-10-23: the app takes the theme's opacity, blur and so on):
    - Hyprland applies them to the windows Omarchy tags for it: its `default/hypr/windows.lua` makes terminals and a short list of apps see-through (0.985 active, 0.96 inactive when read), and Appearance > Windows > Window Opacity (`opaque`, `transparent`, `glassy`) changes them. **Changed 2026-11-22 (owner; Phase 11a Tasks 45 and 51):** a GTK app that Omarchy doesn't tag stays solid, so the app **draws its own window and card backgrounds with the alpha of Omarchy's Window Opacity**, read from its toggle files (`toggles/hypr/window-opaque.lua`, `window-glassy.lua`; both absent is `transparent`), and asks for the blur with `backdrop-filter` as Omarchy's own `glass.css` does; with OpenDeepCool's own theme the same three words, and sharp or rounded corners, are the service's settings. The app ships no Hyprland window rule (rule 14), and users' own window rules still apply.
    - For its own surfaces, the app takes the alpha values of the current theme's `shell.toml`: background, and the hover, focus, selected and pressed fill and border alphas that Omarchy's shell uses. **Changed 2026-12-15 (owner, Phase 12 plan D15, a change of scope):** while the app follows the Omarchy theme, it also reads the user's own `~/.config/omarchy/shell.toml`, merged over the theme's key by key, the user's keys winning, as Omarchy's shell merges them (its `shell/Commons/Color.qml`, `mergeShell`, read 2026-12-15), and follows it live; it never reads that file under OpenDeepCool's own theme, and writes nothing there (design D78).
    - Evidence: system: Omarchy's Hyprland defaults and the current theme folder, read 2026-10-23. Which `shell.toml` keys map to which widget is decided in the Phase 10 design.
  - **Elsewhere**, or when that file is missing or unreadable, the app uses OpenDeepCool's own default theme, designed with the screens in Phase 10.
  - **After v1, other desktops:** the XDG Desktop Portal's Settings interface gives a desktop's light/dark preference (`color-scheme`) and accent colour (`accent-color`), with a `SettingChanged` signal, on desktops that implement it. Setups without a standard need a theme folder that the user picks.
- **Build and run**: `cargo build --release` produces native binaries, so running them needs no Rust toolchain. They link to the system GTK4, which Arch's `gtk4` package provides together with the icon theme and fonts the app uses (archlinux.org, read 2026-11-17).
- **Packaging** (owner, 2026-10-25): one PKGBUILD, so pacman tracks every installed file, offered two ways: as an **AUR** package, and from **GitHub** by cloning the repository and running `makepkg -si`. Both are tested installing and uninstalling in a throwaway Arch container. The official repositories can only follow later, if the AUR package gets popular and an Arch Package Maintainer adopts it (Arch Wiki, Arch User Repository, read 2026-10-25). It follows Arch's official guidelines and is made as secure as each part allows (owner, 2026-11-10: "follows official Arch guidelines to stick with the best practices in terms of security, system design, system philosophy and maintainability"; "make it the most secure possible"):
  - like every Arch package, it turns nothing on at install ("Arch Linux … does not enable most services on installation", Arch Wiki, systemd, read 2026-11-10). The user turns OpenDeepCool on once, with the settings app's **Start at boot** switch, which asks for the administrator's password, or with `systemctl enable --now opendeepcool.service` and `systemctl --global enable opendeepcool-audio.service`, which the install message prints, with `systemctl --user start opendeepcool-audio.service` for the session that's open (owner, 2026-11-11). From then on the service starts at every boot. This supersedes enabling at install (owner, 2026-10-25 and 2026-10-26);
  - the switch runs a small root program of OpenDeepCool's through `pkexec`, under its own polkit action, which asks for the administrator's password at every change; it takes only `on` or `off`;
  - an upgrade restarts a running service through the systemd package's own `systemd-hook restart`, as openssh does. No pacman step reaches into users' sessions: the sound helper moves to its new program by itself;
  - removing the package stops and disables what the user turned on;
  - the service's programs live in `/usr/lib/opendeepcool/`, off `PATH` (Arch package guidelines); every unit is hardened as far as its job allows; namcap's binary checks pass; release builds check overflows; two builds of the same source are identical;
  - the PKGBUILD builds a published tag, fetched through git, checked by makepkg's checksum of the tag's files and by the tag's PGP signature, from one long-lived key the owner holds (owner, 2026-10-27 and 2026-11-10; Arch package guidelines: "Sources should be verified using PGP signatures wherever possible"; solution review P11-06, P11-17);
  - the AUR gets the package from `v1.0.0`; the alpha and the beta are GitHub pre-releases, installed the GitHub way (owner, 2026-10-27; Phase 13).
- **Reverse-engineering environment** (development only, never shipped):
  - DeepCreative 1.2.14 is extracted from the owner's installer and run under Wine (11.17 in Phase 1, 11.20 in Phase 3) in its own prefix, with networking blocked.
  - Its Electron build honours Node inspector arguments (fuse `EnableNodeCliInspectArguments`), so the research tools can set its readings inside the main process. A script hook doesn't see its USB writes, which come from native code, so a small logger on the LP360's device node records them (Phase 1 report).
  - `usbmon` and `strace` serve as cross-checks.
  - Raw captures stay local, outside the repository.
  - Kept as a spare until `v1.0.0` is released (owner, 2026-10-27); no plan runs it. Its sandbox blocks only the network, so before any new run it's narrowed to what the app needs, and any TCP bridge to its debug sockets is stopped at the end of each session (solution review P1-01).

**Testing Strategy** (owner's requirement, 2026-10-22: every combination is tested automatically, not by hand)

The LP360 only shows the 14×14 picture each message carries; mode, metric, unit, rotation and scrolling are all computed on the PC. So every combination can be checked automatically by comparing frames. The owner's eyes proved, once, in Phase 3, that DeepCreative's bytes show the intended pictures; OpenDeepCool sending the same bytes carries that proof over. From Phase 5 on, no test needs a person (owner, 2026-10-24: discovery needed the owner, implementation doesn't).

- **Test matrix:** every mode × the four rotations × °C/°F where a temperature is shown, scrolling included: 112 combinations when it was written (DeepCreative's modes 1–22 and OpenDeepCool's Dancer, mode 23); the modes are now 1–26 but 17, and `docs/spec/frames/` holds the cases and scenarios of all of them, each with several values (Phase 3 plan, Test matrix). In every case each metric gets its own distinct, non-zero value, so a mode that draws the wrong metric fails.
- **Movement scenarios** (owner, 2026-10-24): tests of the Rust implementation against OpenDeepCool's own rules, never against DeepCreative, which handles these cases differently. The display's behaviour over time is tested as scenarios S1–S19 in `docs/spec/display.md` (Test scenarios): values crossing 99/100 in every order and at every point of the cycle, length changes, dashes, mode, unit and rotation changes, start-up, reconnect and impossible readings. Every scenario runs in every mode that shows a value, both temperature units, single and combined values, and all four rotations; the modes without values run the switch, rotation, start-up and reconnect scenarios. The expected frame of every tick is generated from the spec's rules, like the expected frames.
- **Expected frames:** `docs/spec/frames/` holds the expected frame of every matrix case as a text picture. Phase 3 generates it from the spec's rules and confirms it against DeepCreative's captures. It's the oracle for the layers below, so the program's output is never compared with the program's own code. Its generator is a separate Rust program in `tools/oracle/` from Phase 5, sharing no code with OpenDeepCool, and a test in the guard and CI regenerates the frames and fails on any difference (owner, 2026-10-27; solution review P3-01; in Rust: owner, 2026-10-28).
- **Layer 1, unit (CI):** drawing is pure, in two parts (2026-10-24): the picture is a pure function of mode, readings and unit, and its movement a pure state machine of the changes and ticks (`display.md` Movement, precisely). Tests run every matrix case and every movement scenario against the expected frames; a failure prints both pictures. Property tests add random inputs for these rules:
  - four quarter turns give back the original;
  - drawing with a rotation equals rotating the finished frame;
  - between resets, each frame is the previous one shifted one column, or the same;
  - a strip that needs no scrolling stops only at home;
  - each value rule matches the spec's table.

  Crates are chosen in the Phase 5 plan.
- **Layer 2, differential (local):** re-encodes every captured DeepCreative message and expects identical bytes (Phase 5), and replays the captured DeepCreative sweep steps from `research/` through the Rust renderer and expects 0 differing pixels, for every step where OpenDeepCool's rules agree with DeepCreative's (for example two-digit usage or °C in one band). Steps where they differ on purpose (no caps, °F and power static at 99 or less, centring, owner decisions of 2026-10-24) are listed and skipped, never compared. The captures are git-ignored, so this runs on the owner's PC before each mode's commit, not in CI. It retires with the captures once `v1.0.0` is out, and layer 1's expected frames stay the proof (owner, 2026-12-16; Phase 13 plan D11).
- **Layer 3, integration (CI):** the service runs against a fake device, a fake clock, fake sensor files and a fake audio source. The fake sensor trees cover every driver rule, each built from its driver's kernel documentation, plus PCs with one GPU and several GPUs. Decoding what it sent checks:
  - message format and checksum;
  - frame timing and the 100 ms scroll tick;
  - mode switches, and settings such as rotation changed while it runs;
  - reconnecting after the device disappears.
- **Layer 4, end to end on the real LP360:**
  - **automated:** the service drives the real cooler through one example of each mode and of each test type (owner, 2026-10-26), records every report it actually wrote, and compares them with the expected frames. Unattended.
    - The test types are a scenario type, rotation, scrolling, dashes, a mode switch, reconnect, the wake-up from standby, start-up, frame timing (from Phase 7) and Music's delay.
    - The whole matrix, and every scenario at every position and rotation, runs in layers 1 and 3. There the clock is fake and the cross takes seconds; on the real cooler, at the real 100 ms tick, it would take days.
  - **real where present, fake where absent** (owner, 2026-10-24: the dev program runs on other computers too): the run probes the PC it runs on, for the cooler and the CPU and GPU drivers.
    - A device that is present and usable is tested for real.
    - An absent one gets the same checks against fakes.
    - One that is present but unusable (for example without the dev access setup) fails with its fix, never falls back.
    - `odc-e2e --require <list>` names what must run real on a given PC (on the owner's PC, the list comes from `docs/local/`). Layer 4 is the `odc-e2e` program, with its options as flags given at start, never environment variables (owner, 2026-10-24); it runs all its examples, unattended, every time.
    - Every run prints which mode each device used.
  - **attended tour, optional** (owner, 2026-10-24): `odc-e2e --attended` shows one case of each kind and of each edge case on the cooler and asks the owner to confirm each; it's for the owner's own look and never gates anything.
  - **no person (rule 3):** nobody looks at the cooler. Layer 2's byte-for-byte match with the captures the owner checked in Phase 3 proves bytes → picture and orientation.
- **Music Mode spectrum:** OpenDeepCool's own analysis, so it isn't compared with DeepCreative. Synthetic tones must light the columns the Phase 9 design predicts, and every spectrum frame must follow the layout rules (solid bars from the bottom, bottom row lit, at most one peak dot above each bar, height limits) in every rotation.
- **When they run:** layers 1 and 3 on every push (GitHub Actions, in an Arch Linux container: owner, 2026-10-27; solution review P4-05) and in the pre-commit guard from Phase 5, for commits that touch code, packaging, the oracle, the design, the guard, CI or a document the tests read: the frames, the D-Bus contract, `music.md` (the oracle reads the Dancer's pictures there), the parity checklist, the README and the changelog (owner, 2026-10-27; solution review P5-08, whose rule is that what the tests read triggers them; `music.md`, the parity checklist and the README from Phase 12, the changelog from Phase 13), a removal of any of these included, and a removal of any spec file, which a checklist row may link to (Phase 12 code review); layers 2 and 4 before each mode's commit (rule 4). The tests that start a headless weston are a target of their own, outside `cargo test --workspace` and the package's `check()`, so those need no display; CI runs them.

**Technical Risks**

| Risk | Likelihood | Mitigation |
|---|---|---|
| DeepCreative won't start under Wine (Electron 23, its Windows services, WebView2, .NET helpers) | M | Run `DeepCool.exe` directly, without the installer; try Chromium flags (`--no-sandbox`, `--disable-gpu`) and winetricks components; then Proton. Last resort: static analysis plus recreation guided by the owner |
| Wine can't reach the LP360 over USB | M | Log frames with a hook inside the app; present a virtual HID device (Linux `uhid`) with the LP360's IDs; use `usbmon` to confirm |
| Main-process logic is compiled V8 bytecode | H (certain) | Capture at runtime under Wine; decompile only if needed |
| DeepCreative tries to update itself or the firmware | L | Network blocked during the Wine run; decline any prompt |
| CPU power counter is root-only (kernel fix for CVE-2020-8694) | H (certain) | An install-time udev rule gives only the display service's group read access to the package zones' `energy_uj` (Phase 6 Task 6) |
| A driver behaves differently from its documentation on hardware we can't test | M | Rules come from kernel docs and are tested with fake trees; a reading that fails shows as unavailable, never as a wrong number; the spec marks such rules "not tested on hardware" |
| No reliable way to tell a dedicated GPU from an integrated one for some driver | M | Phase 6 verifies a signal per driver from primary sources; where none exists, the owner decides |
| hwmon/DRM index changes between boots | H | Look up by name or driver, never by index |
| A USB write or a sensor read blocks (the kernel allows a USB write up to 5 s) | M | Device writes and sensor reads run in their own threads, so the tick never waits; a systemd watchdog restarts the service when a thread stops making progress (owner, 2026-10-26) |
| Omarchy changes where or how it stores the current theme | L | The app falls back to its default theme and logs why; the spec records which files it reads |
| Automated e2e tests need hardware or root (`/dev/uhid` is root-only) | M | Fake transport in CI; the automated real-device run (Testing Strategy, layer 4) uses the udev rule's group, so it needs no root and no person |

---

## How Agents Work on This Project

This project spans many sessions and possibly several coding agents, so the way they work is part of the product plan, not an afterthought. The instruction files are drafted now and committed in Phase 2.

- **`AGENTS.md`** is the single rulebook for every coding agent. It holds:
  - the start-of-session checklist
  - the working method
  - the owner's rules: never guess; ask as soon as in doubt; testing needs no person; small commits; tests with every step; no DeepCool material in the repo; no undocumented system changes; v1 scope limits; Rust for the program, its tests and its tools (owner, 2026-10-28)
  - verified facts and the repository layout
  - It stays under 200 lines, as Claude Code's docs recommend.
- **`CLAUDE.md`** starts with `@AGENTS.md`, so Claude Code loads the same rules at every session start. It then adds Claude-only notes: which PRP commands to use, the REA skill for reverse engineering, and Context7 for library docs.
- **Source-of-truth chain**, which agents read in this order:
  1. this PRD (scope, decisions, and the phase table as the only progress record)
  2. the current phase's plan in `docs/prp/plans/`
  3. the spec in `docs/spec/`
  4. the latest report in `docs/prp/reports/`
  5. git history
- **Start-of-session checklist**: read the PRD, find the current phase, open its plan and latest report, check `git status`/`git log`, and tell the owner the phase and step before changing anything.
- **One implementation, one commit** (owner's rule, 2026-10-22): each display mode and each combination, e.g. Load Mode → Combined CPU/GPU, gets its own implement → test (unattended end-to-end run on the cooler included) → exactly one commit. Several modes are never batched together.
- **Privacy** (owner's rule, 2026-10-22):
  - Nothing personal or specific to the owner's PC goes into git: no names or emails, serials, hardware models, BIOS/firmware, OS versions, login or disk setup, local paths.
  - Machine facts the implementation needs live in one git-ignored file, `docs/local/machine.md`. `AGENTS.md` references it, and `CLAUDE.md` imports it so agents always see it.
  - The commit guard rejects any commit containing the sensitive values listed in that file, and any commit made without the GitHub no-reply identity.
  - The same holds for all other outward-facing text: tag messages, release notes, the AUR, issues and published pages. Queries to outside services, such as web searches, never carry personal identifiers (names, emails, usernames, serials, local paths) or the login and disk setup; they may name a part or driver when a task needs it (owner, 2026-10-27; solution review P2-04, P2-05).
- **Staying on track**:
  - Work only on the current plan step.
  - Re-read the step after a context compaction or long pause.
  - If a plan is wrong, stop, ask the owner, and fix the document first.
  - After a phase's plan, and before implementing it, review it into `docs/prp/solution-reviews/` and cross its findings with the owner. Only accepted findings change the PRD, the plan or the spec (owner, 2026-10-26).
  - Update the phase table whenever a phase changes state.
- **Enforcement**: Claude Code's docs say instruction files are context, not enforced configuration. A git pre-commit guard therefore backs up the critical rules for any agent or person:
  - from Phase 2, it rejects DeepCool material and oversized files;
  - from Phase 5, it also runs format, lint and tests, checks the identity git will record, and rejects binary files; a push-time check re-checks every commit and tag before it leaves the PC, and CI checks every commit's identity (owner, 2026-10-27; solution review P2-01 to P2-03). From then on the guard is a Rust program, `tools/guard/`, which git's hook files start (owner, 2026-10-28);
  - from Phase 12, it also builds the documentation with warnings as errors, private items included, and so does CI (owner, 2026-12-04; Phase 12 plan D14).

---

## Implementation Phases

<!--
  STATUS: pending | in-progress | complete
  PARALLEL: phases that can run concurrently (e.g., "with 3" or "-")
  DEPENDS: phases that must complete first (e.g., "1, 2" or "-")
  PLAN: link to generated plan file once created
  REPORT: link to the implementation report once implemented
  PR: link to the pull request once opened
-->

| # | Phase | Description | Status | Parallel | Depends | Plan | Report | PR |
|---|-------|-------------|--------|----------|---------|------|--------|----|
| 1 | Wine reference spike | Run DeepCreative under Wine with the real LP360 and log what it sends; the result may change this plan | complete | - | - | - | [report](../../research/phase1-wine-spike.md) | - |
| 2 | Repository bootstrap | git, README, MIT license, .gitignore, agent instructions (AGENTS.md, CLAUDE.md), commit guard, PRD and research docs, public GitHub repo | complete | - | 1 | - | - | - |
| 3 | Functionality & protocol spec | Full spec of LP360 + DeepCreative + board sensors; parity checklist validated by the owner | complete | - | 1, 2 | [plan](../plans/phase-3-functionality-protocol-spec.plan.md) | [report](../reports/phase-3-functionality-protocol-spec.report.md) | - |
| 4 | Implementation plans | One PRP plan per implementation phase (5–11) | complete | - | 3 | - | [report](../reports/phase-4-implementation-plans.report.md) | - |
| 5 | Device & protocol core | Rust workspace, frame encoder, LP360 USB writer that reconnects, udev rule, dev access tool | complete | - | 4 | [plan](../plans/phase-5-device-protocol-core.plan.md) | [report](../reports/phase-5-device-protocol-core.report.md) | - |
| 6 | Sensors | All metrics on any PC: driver rules and GPU choice; tested against fake sysfs trees | complete | - | 5 | [plan](../plans/phase-6-sensors.plan.md) | [report](../reports/phase-6-sensors.report.md) | - |
| 7 | Service, settings & Load (MVP) | System service, start at boot, saved settings, D-Bus and polkit, Load Mode (modes 1–6) | complete | - | 5, 6 | [plan](../plans/phase-7-service-settings-load-mode.plan.md) | [report](../reports/phase-7-service-settings-load-mode.report.md) | - |
| 8 | Temperature & Power | Temperature and Power (DeepCreative's Temperature Guardian and Power Guardian) | complete | - | 7 | [plan](../plans/phase-8-temperature-power.plan.md) | [report](../reports/phase-8-temperature-power.report.md) | - |
| 9 | Music | Audio capture, spectrum, the three Music variants and the Dancer | complete | - | 7, 8 | [plan](../plans/phase-9-music.plan.md) | [report](../reports/phase-9-music.report.md) | - |
| 10 | Settings app | GTK4 app, Omarchy theme and default theme, all settings screens, preview | complete | - | 7, 8, 9 | [plan](../plans/phase-10-settings-app.plan.md) | [report](../reports/phase-10-settings-app.report.md) | - |
| 11 | Packaging & final validation | Install/uninstall that removes everything, footprint docs, release build, full unattended parity run | complete | - | 8, 9, 10 | [plan](../plans/phase-11-packaging-final-validation.plan.md) | [report](../reports/phase-11-packaging-final-validation.report.md) | - |
| 11a | Settings app UI review | The owner's review of the app: fans and pump leave the product, the app's header, pages, window and theme, live tiles, and pairs of values centred on the cooler | complete | - | 10, 11 | [plan](../plans/phase-11a-settings-app-ui-review.plan.md) | [report](../reports/phase-11a-settings-app-ui-review.report.md) | - |
| 12 | Deep review | Seven specialists in turn (architecture, security, Rust, Arch Linux, clean code, UI/UX, code review) review the whole project, fix what they can justify and commit it; then integration, final validation and handover | complete | - | 11a | [plan](../plans/phase-12-deep-review.plan.md) | [report](../reports/phase-12-deep-review.report.md) | - |
| 13 | Releases | Alpha and beta as GitHub pre-releases, a month each; `v1.0.0` on GitHub and the AUR; DeepCreative deleted | in-progress | - | 11, 11a, 12 | [plan](../plans/phase-13-releases.plan.md) | - | - |

### Phase Details

**Phase 1: Wine reference spike** (moved first by the owner on 2026-10-22: "test the deepcool with wine before doing anything. If it doesn't work it will change our plan")
- **Goal**: Prove or disprove that DeepCreative, running under Wine on this PC, can drive the real LP360, and that we can record what it sends.
- **Scope**:
  - run `DeepCool.exe` from the extracted files, without installing, in a dedicated Wine prefix with the network blocked
  - attach a logger to its USB HID calls
  - the owner confirms on the cooler what the display shows
  - capture at least one mode end to end
  - verdict: PROVEN, DISPROVEN or CONDITIONAL
- **Success signal**: A verdict backed by evidence. If proven, the logged frames for at least one mode match what the owner sees on the display.

**Phase 2: Repository bootstrap**
- **Goal**: Public repository holding the project's first state (owner's workflow step 1).
- **Scope**:
  - `git init`
  - README covering purpose, status and "not affiliated with DeepCool"
  - MIT LICENSE
  - `.gitignore` that excludes DeepCool files, captures, the Wine prefix and build output
  - agent instructions:
    - `AGENTS.md` holds the rules for every coding agent, plus the start-of-session checklist
    - `CLAUDE.md` imports it with `@AGENTS.md` and adds Claude Code specifics
  - a git pre-commit guard that rejects DeepCool material (installer, extracted app files, captures) and oversized files (proposed; it gains build/test/lint checks in Phase 5)
  - this PRD and the research notes under `docs/`
  - create the public GitHub repository and push
- **Success signal**: The repository is visible on GitHub with the docs, and nothing from DeepCool is committed.
- **Done 2026-10-22**: <https://github.com/dtmarangoni/OpenDeepCool> (public, branch `main`). The guard was tested by force-adding a vendor PDF, which it rejected.

**Phase 3: Functionality & protocol spec**
- **Goal**: A complete document of what DeepCreative does with the LP360 and the board (owner's workflow step 7).
- **Scope**:
  - every mode, option and effect, with captured frames and timing
  - every USB message
  - the sensor source for each metric
  - the fan input mapping on this board, confirmed with the board's manual and a check by the owner (removed from the product on 2026-11-18; see the Decisions Log)
  - the parity checklist, with each item validated by the owner on the device
- **Success signal**: The owner signs off the parity checklist as complete and correct.
- **Done 2026-10-23**: the owner signed off the [parity checklist](../../spec/parity-checklist.md) (73 rows). Outputs are in [`docs/spec/`](../../spec/): protocol, display (full test matrix), Music Mode, sensors, settings, expected frames, checklist. Report: [phase-3-functionality-protocol-spec.report.md](../reports/phase-3-functionality-protocol-spec.report.md).
  - Found in the final checks: after a static mode, DeepCreative replays the paused text of the last scrolling mode, with stale readings, before the new text. OpenDeepCool never does, and the transition tests of Phases 7–8 check it ([display spec](../../spec/display.md#mode-switches)).
  - Owner decisions on 2026-10-23: sensors work on any PC, a sandboxed system service, automatic sensor detection, the GPU choice rules, the cooler-only scope, and the display going blank on its own when the service stops.
  - Still open: `03 08`'s meaning is unverified (sent as DeepCreative does).

**Phase 4: Implementation plans**
- **Goal**: An implementation-ready plan for each of phases 5–11 (owner's workflow step 9).
- **Scope**: `/prp-plan` for each phase. Each plan includes its tests in the four layers of the Testing Strategy, with the matrix cases it covers, and the owner's validation steps.
- **Success signal**: Plans committed; each one lists files, tests and acceptance checks.

**Phase 5: Device & protocol core**
- **Goal**: Reliable frames to the LP360 without root.
- **Scope**: the workspace; frame encoder and checksum; a USB writer that reconnects, and starts a new conversation on request (for the wake-up from standby); the udev rule; a Rust dev tool that installs and removes the development access setup (owner, 2026-10-28). The developer test-pattern binary is dropped: the unattended real-device test writes expected frames instead (owner, 2026-10-24). The expected-frame generator comes into the repository, rewritten in Rust in `tools/oracle/`, with a regeneration check (owner, 2026-10-27 and 2026-10-28).
- **Tests**:
  - unit: encoding, checksum, rotation (property tests); the expected-frame loader and picture diff the later phases reuse
  - integration: fake transport and fake sysfs trees (a virtual `uhid` device needs root, so it isn't used)
  - differential: every captured DeepCreative message re-encoded byte for byte
  - e2e, unattended: mode 1's `42%` written to the real cooler unrotated and in one rotation, every written report recorded and compared with the expected frames; a disconnect and reconnect of the real cooler, and a new conversation on the same connection (the device side of the wake-up). All four rotations are checked in the unit tests (owner, 2026-10-26: one example of each test type on the cooler)
  - CI: GitHub Actions and the pre-commit guard run layers 1 and 3; the guard, its push-time check and a CI job enforce the privacy rules
- **Success signal**: All test layers pass unattended, on the real cooler, without root.

**Phase 6: Sensors**
- **Goal**: Read every metric the display shows, correctly, on any PC, as the display service's unprivileged account.
- **Scope**:
  - CPU temperature, usage and power, on Intel and AMD
  - GPU temperature, usage and power of the chosen GPU: `amdgpu`, NVIDIA through NVML, and other drivers where their documentation gives the reading
  - the GPU choice: telling dedicated from integrated GPUs (verified per driver), the priority rule, the saved choice
  - RAM
  - the install-time change that lets the service's account read the CPU power counter
- **Tests**:
  - unit: parsers, rule matching, GPU ranking
  - integration: fake sysfs and proc trees for every driver rule, one and several GPUs, missing and failing readings
  - e2e: values compared against `sensors` on the owner's PC
- **Success signal**: Values match the system tools within each metric's resolution on the owner's PC, and every rule passes its fake-tree tests.

**Phase 7: Service, settings & Load (MVP)**
- **Goal**: Deliver the MVP.
- **Scope**:
  - systemd system service (dedicated user, sandboxed) and the settings file in its state directory
  - the D-Bus interface and polkit authorization the settings app will use (the app's side is Phase 10), for the active local session only, reads included (owner, 2026-10-26)
  - back from standby: after every wake-up, a new conversation with the cooler and new reading intervals (owner, 2026-10-26)
  - Load Mode as defined in the spec: modes 1–6, Separate (CPU, GPU, RAM usage) and Combined (CPU/GPU, CPU/RAM, GPU/RAM) ([display.md](../../spec/display.md#modes)); temperatures are Temperature Guardian (Phase 8) and Full/Split Screen is Music Mode (Phase 9)
  - the 100 ms tick, mode switches, unavailable values drawn as dashes ([display.md](../../spec/display.md#unavailable-values))
  - the dev copy of the service on the owner's PC, for the unattended end-to-end tests
- **Tests**:
  - unit: renderers against the expected frames for every Load Mode matrix case
  - differential: DeepCreative's Load Mode captures, 0 differing pixels
  - integration: service → fake device
  - e2e, unattended: one example of each Load mode and of each test type on the cooler; the start check: the running service's first frame, after `03 08`, is the configured mode, checked from the service state and the recorded frames (no reboot; owner, 2026-10-25)
- **Success signal**: The service, enabled for boot and running with nobody logged in, shows the configured mode with no action, as the start check proves (no reboot; owner, 2026-10-25).

**Phase 8: Temperature & Power**
- **Goal**: Temperature and Power (DeepCreative's Temperature Guardian and Power Guardian) as defined in the spec.
- **Scope**: renderers, the scrolling layout and timing from the spec, with every value drawn in full: automatic scrolling when a value doesn't fit. Guardian warnings (thresholds) come after v1 (owner, 2026-10-24).
- **Tests**:
  - unit: renderers against the expected frames for every Temperature and Power matrix case, and values of one to four digits, plus 10 000 and more (capped at 9999)
  - differential: DeepCreative's Temperature Guardian and Power Guardian captures, 0 differing pixels
  - integration: service with simulated sensor values
  - e2e, unattended: one example of each mode and of each new test type on the cooler
- **Success signal**: These modes' checklist items pass.

**Phase 9: Music**
- **Goal**: The three Music variants and the Dancer.
- **Scope**: the audio helper and its link to the service, PipeWire capture, FFT, renderers.
- **Tests**:
  - unit: spectrum from synthetic signals; emoji and value areas against the expected frames in every rotation and unit; spectrum layout rules
  - differential: DeepCreative's Music Mode captures, top areas only
  - integration: audio file → frames
  - e2e, unattended: one example of each mode on the cooler, with test audio played through a virtual output, and the delay measurement
- **Success signal**: These modes' checklist items pass, and the measured delay from sound to frame is at most 150 ms for 95 % of frames (owner, 2026-10-25).

**Phase 10: Settings app**
- **Goal**: A GTK4 app that follows the Omarchy theme, with its own default theme elsewhere, and exposes every option.
- **Scope**: screens for all modes and settings, including the GPU dropdown (only when the PC has more than one GPU); cooler and service status; preview; the Omarchy theme with live reload, and the default theme; IPC client with polkit authorization ([settings.md](../../spec/settings.md#what-the-settings-app-must-offer)).
- **Design** (owner, 2026-10-22): feature parity with DeepCreative, not interface parity. The `ui-ux-designer` agent (`.claude/agents/ui-ux-designer.md`) designs the screens and mockups before the plan is written: modern, minimalist, clean, fast. DeepCreative's tabs and its Combined/Separate split aren't required; every mode must stay reachable. The app covers only the cooler, which keeps it small (owner, 2026-10-23).
- **Tests**:
  - unit: view models
  - integration: app ↔ service IPC
  - e2e, unattended: automated UI tests switch themes and modes, and start the app with no Omarchy theme
- **Success signal**: The app follows `omarchy-theme-set` live, shows the default theme when it finds no Omarchy theme, and every setting is reachable.

**Phase 11: Packaging & final validation**
- **Goal**: Clean install and uninstall, plus full parity sign-off.
- **Scope**: one PKGBUILD, for the AUR and for a GitHub clone with `makepkg -si` (owner, 2026-10-25), with the system user, units, udev rule and polkit policy; install and uninstall docs listing every file; release build; a full unattended checklist run; an uninstall that removes everything (System Footprint); Arch's guidelines, as securely as each part allows (owner, 2026-11-10): the package turns nothing on at install, the settings app's Start at boot switch or two printed commands do; every unit is hardened; release tags are signed; builds are reproducible. On the owner's PC, `odc-dev teardown` removes the development copy before the package is installed, and the package never touches it (owner, 2026-11-10, superseding 2026-10-24). Then the dev copy's test access (the owner's account in the service's group, and the reconnect rule) comes back after the package install, with one approved step, for the full run (owner, 2026-10-27). The releases follow in Phase 13 (owner, 2026-10-27; Phase 12 until 2026-11-25).
- **Tests**:
  - integration: install → uninstall, both from the AUR and from a GitHub clone, in a throwaway Arch container (built rootless with `pacstrap -N`, entered with `arch-chroot -N`, never booted; owner, 2026-10-25) leaves it exactly as before: files, users, groups, udev rules, enabled units, permissions and saved data
  - e2e, unattended: the package installed on the owner's PC and turned on with the app's switch; the service passes the start check, and the full checklist run passes against it: every case in-process, one example of each mode and test type on the cooler. No reboot (owner, 2026-10-25)
- **Success signal**: The checklist is at 100% against the installed package, and uninstalling leaves nothing behind.

**Phase 11a: Settings app UI review** (owner, 2026-11-18)
- **Goal**: Make the changes the owner asked for after reviewing the Phase 10 app as built, before the alpha is built.
- **Scope**:
  - **Fans and pump leave the product**, with the board-sensor detection that exists only for their chip, and their facts move to `docs/spec/fans-and-pump.md`; the completed phases' own records stay as written (D1).
  - **The app:** the header (title centred, a gear and a close icon, a back icon on the Configuration page), no Display tab, Refresh an icon on the display page, the temperature unit in Configuration, labels beside their controls, smaller switches, a window of its content's size that asks to float, and a Theme card first in Configuration, with OpenDeepCool's own theme designed for it and the choice kept by the service.
  - **Live tiles:** every tile shows its mode with the live readings, all together; the service sends frame watchers the readings and the sound's levels (D4).
  - **The owner's second list** (2026-11-19, after the package was installed on the development PC): sixteen small changes to the app's texts, spacing and sizes and to the Start at boot password prompt (a polkit action each for turning on and off, with their own wording), no terminal commands in the app (they stay in the README), each its own task and commit before the build for review (plan D9, C11–C26).
  - **The owner's third list** (2026-11-22, after the new build was installed and before the owner's review): nine more small changes: no "Turning on…" or "Turning off…" line under the Start at boot switch, the switches top-aligned with their labels, the sliders' knobs in the switches' knob colour, the Display and Configuration titles centred in the right panel, more room under those titles, a smaller gap between the Configuration cards, the "Refreshed" notice three times as far from the panel's foot, and the Refresh tooltip "Refresh the display readings"; each its own task and commit (plan D10, C27–C35, Tasks 33–41), and the build for review moves to Task 53.
  - **The owner's fourth list** (2026-11-22, after the package with the third list was installed): eleven changes, each its own task and commit (plan D11, C36–C46, Tasks 42–52): two more spacing steps, OpenDeepCool's own Dark and Light themes redesigned, the window following Omarchy's Window Opacity (opaque, transparent, glassy) with the system theme, "Appearance" for "Dark or light", a Default Theme subcategory in the Theme card with Appearance, Window Opacity and Window Corners (sharp, rounded), kept by the service and disabled while the system theme is used, and twenty original emoji animations on a page for the owner to choose from. The build for review moves to Task 53.
  - **The owner's fifth list** (2026-11-23, with no tests until the owner is satisfied): six changes, each its own task (plan D12, C47–C52, Tasks 53–57): the docs say "Use system theme" supports only Omarchy; OpenDeepCool's own Dark and Light themes redesigned as an ocean and ice palette (Meltwater); one text size for each level; nothing selected or focused by the pointer; and the owner's three picks of the twenty emoji (Lub-dub, Coffee break, Cat tail), each as a mode over the spectrum (14–16) and alone (24–26), DeepCreative's four removed and mode 17 left unused. The build for review moves to Task 64.
  - **The owner's sixth list** (2026-11-23, after the package of the fifth was installed; plan D13, Tasks 58–59): the Music tiles in three rows of five in the owner's order, the three usage tiles named load, no emoji animation without sound (an emoji runs only while sound plays, on the cooler and on its tile), and new default Dark and Light themes, Dusk and Snowday, from the colours of a post (Folk & Fey's Cool Blue Forest).
  - **The owner's seventh list** (2026-11-24, after the package of the sixth was installed; plan D14, Tasks 60–61): the app's title in the header bar one step above the page titles, and a light theme that is not bad (the designer is given a screenshot of the installed app). The build for review and the sign-off are Task 64.
  - **The owner's eighth list** (2026-11-24, after the package of the seventh was installed; plan D15, Task 62): the own light theme is too bright, so its lightest surfaces are toned down (the designer first). The build for review and the sign-off are Task 64.
  - **The owner's ninth list** (2026-11-24, after the package of the eighth was installed; plan D16, Task 63): while the system theme is followed, the Default Theme section (heading, titles and buttons) must look disabled, in the disabled colour, so the user sees and understands it (the designer first). The build for review and the sign-off are Task 64.
  - **The owner's closing request** (2026-11-24, after the ninth list was installed and the owner wrote that the UI refinement is done for now; plan D17, Task 64): organise the house. Two reviewer agents read the whole repository for leftovers and for code structure (modularity, reuse, maintainability, performance), and what they find is fixed in commit-sized, behaviour-preserving steps (documents, dead code, duplicated tables and enums, oversized files, names), then the complete test, a new package and the sign-off run on that build (Task 65).
  - **On the cooler:** pairs of values centred as one block (D2). The Dancer stays as it is, already centred sideways (D3).
  - **Then:** the designer's review of the whole design, a review of all the app's code, a new build, and the owner's review.
- **Tests**:
  - unit and integration: the expected frames of the changed modes, regenerated by the oracle, with every other mode unchanged; the view model, the live tiles and the theme file; the contract and its refusals;
  - e2e, unattended: the app's AT-SPI run, the real cooler's examples of each changed mode, the package test, and the full run on the installed package.
- **Success signal**: The owner reviews the new build and signs the phase off, and every acceptance criterion in the plan passes unattended.
- Its plan and its [solution review](../solution-reviews/phase-11a-settings-app-ui-review.review.md) are written; the owner crosses the review before its first task.

**Phase 12: Deep review** (owner, 2026-11-25)
- **Goal**: Raise the whole project's quality before the alpha: its architecture, security, Rust and Arch Linux practice, clean code and design patterns, the settings app's UI and UX, and its correctness, each judged against the official documentation of the technology concerned.
- **Scope** (the owner's guideline, [`final-deep-review-guideline.md`](../final-deep-review-guideline.md), and the [plan](../plans/phase-12-deep-review.plan.md)):
  - eleven sub-phases, one at a time: the initial assessment; seven specialist subagents in turn (software architecture, software security, Rust, Arch Linux, clean code and design patterns, UI/UX through the `ui-ux-designer` agent and an implementer, and an independent code review); the cross-phase integration assessment; the final validation; the handover;
  - each specialist reviews the whole repository at its latest commit, writes its report in `docs/prp/deep-review/`, and implements, validates and commits the improvements it can justify, one coherent change per commit (rule 4);
  - the orchestrator changes no code, configuration or tests, and keeps the tracking file `docs/prp/deep-review/deep_review_tracking.md`;
  - the owner's decisions stand: a finding that would change one, the scope or what the cooler shows is a question for the owner, never a change;
  - nothing is pushed during the phase; the sign-off follows AGENTS.md once the owner approves.
- **Tests**:
  - every commit: the guard, and the password-free checks for what it touches (in-process, differential, the app against fakes, GPU ranking, sensors, the rootless package test);
  - once, in the final validation, with the owner's password (owner, 2026-11-25): the package built from the final commit installed on the owner's PC, the full end-to-end run with `--dev-interface`, and the baseline.
- **Success signal**: the seven reports, the tracking file and the final report are complete; every justified improvement is committed and validated; the final validation matches or beats the baseline, and every open issue is listed for the owner.
- Its plan and its [solution review](../solution-reviews/phase-12-deep-review.review.md) are written; the owner answered the review's three questions before the first specialist started.

**Phase 13: Releases** (owner, 2026-10-27; Phase 12 until 2026-11-25)
- **Goal**: Release v1 in stages, then remove DeepCreative from the owner's PC.
- **Scope**:
  - **Before anything else: the owner's review of the settings app** (owner, 2026-11-17; its work is [Phase 11a](#phase-details), 2026-11-18): after Phase 11 is complete and before this phase's plan is written. The owner looks at the app and the mockups and lists the details to change. Each change goes into the spec and the design brief the same turn, through the `ui-ux-designer` agent into `docs/design/` and the mockups, then the app and its tests (`--only app`); a change to what the package installs also runs `--only package`. The alpha is built after it. Two changes are already decided (owner, 2026-11-17): the default theme follows the system's dark or light preference, and the app gets an option to change between dark and light; and the Start at boot switch's note, when no polkit agent can open a dialog, should say what to do.
  - **First, the toolchain** (owner, 2026-11-17): the workspace's `rust-version` and `mise.toml` move to the latest stable Rust that Arch's own `rust` package also has, since the PKGBUILD builds with Arch's cargo, which refuses a newer `rust-version`, and the whole suite runs on it; the owner uses that build through the alpha, the beta and `v1.0.0` (owner, 2026-12-16; Phase 13 plan D12).
  - **Alpha** (`0.1.z`): for the owner's PC; a GitHub pre-release, titled as the alpha, installed the GitHub way; not on the AUR.
  - **Beta** (`0.9.z`): for anyone with an LP360 on Arch; a GitHub pre-release, titled as the beta, installed the GitHub way; not on the AUR.
  - **Each stage** lasts one month, and ends only once every open bug is fixed with its test. Each fix comes out in a new pre-release, which the fixes ready at the same time share, each with its own commit, test and changelog line (owner, 2026-12-16; Phase 13 plan D16).
  - **`v1.0.0`**: a release on GitHub and, for the first time, on the AUR. The D-Bus contract is frozen from then on: any change to `…OpenDeepCool1`, an addition included, goes into `…OpenDeepCool2` (owner, 2026-12-16; Phase 13 plan D10).
  - **Versions**: `0.1.0`, `0.1.1` … for the alpha, `0.9.0`, `0.9.1` … for the beta, and `1.0.0`, the same in `Cargo.toml`, the tags (`v0.1.0`) and the PKGBUILD's `pkgver` (owner, 2026-11-11).
  - **Signed tags** (owner, 2026-11-10): one long-lived PGP key, created once by the owner and named with the project's GitHub handle and no-reply address, signs every release tag; the PKGBUILD accepts only its signature (`validpgpkeys`).
  - **Release tags locked on GitHub** (owner, 2026-12-16; Phase 13 plan D17): before the first release, the repository gets release immutability, and a ruleset that blocks force-pushes to `main` and the deletion of `main` or of a `v*` tag.
  - **A fresh install on the owner's PC** before the alpha (owner, 2026-12-16; Phase 13 plan D6), before the beta, before `v1.0.0` and before each later AUR release (owner, 2026-10-27; solution review P11-09):
    - uninstall everything, and check nothing is left;
    - install fresh, check nothing is on, turn it on with the Start at boot switch's own program, `opendeepcool-boot on`, in the same approved step, then start the sound helper as the switch does, and check the service is active (owner, 2026-12-16; Phase 13 plan D5: one password for the whole check);
    - the owner's settings are saved before and set again after, unattended;
    - the test access comes back with one approved step and the next login.
  - **Last step of v1** (owner, 2026-10-23), once `v1.0.0` is released: delete DeepCreative completely from the owner's PC. That's the Wine prefix (`research/wine/`), the extracted app, the captures, the static-analysis extracts, the research tools that only work with it (all in `research/`), and the installer copy. The owner confirms the list before anything is deleted. The oracle generator stays, committed in `tools/oracle/`. Layer 2 retires with the captures: its tests, its AGENTS.md command and rule 5's bullet go (owner, 2026-12-16; Phase 13 plan D11).
  - Its plan and solution review are written when Phase 12, the deep review, is done (owner, 2026-11-25; first planned for after Phase 11).
- **Tests**:
  - integration: the package test (Phase 11) against each published tag, and against the AUR from `v1.0.0`; each upgrade from the previous published version
  - e2e, unattended: the fresh install on the owner's PC before the alpha, before the beta, before `v1.0.0` and before each later AUR release
- **Success signal**: `v1.0.0` is on GitHub and the AUR, and no DeepCreative material is left on the owner's PC.

### Parallelism Notes

Phases run one at a time, in order (owner, 2026-10-27; solution review P4-01): each plan builds on the one before. Phase 6 uses Phase 5's workspace, fake-tree builder, udev rule, dev tool, hardware probe and CI; Phase 9 builds on Phase 8, and Phase 10 on Phases 8 and 9. Phases side by side would put two branches on the same files.

---

## System Footprint

The owner asked for every installed or created item to be listed. The paths are final: [`packaging/FILES.md`](../../../packaging/FILES.md) holds the exact list, with owners and modes, and a test checks it against the repository (Phase 11 plan, Task 1).

**Uninstalling removes everything** (owner, 2026-10-24). pacman removes the files the package installed. It doesn't remove what was created after install: accounts (`pacman -R` runs no `userdel`; Arch forum, unverified until the Phase 11 test) and saved data. The package's removal script removes those, in the "Removed by" column below. The package ships no enable links: the user makes them when turning OpenDeepCool on, and the removal script removes them (owner, 2026-11-10). It also removes every file an administrator made under OpenDeepCool's names in `/etc` and `/run`: the units' copies, masks and drop-ins, links made by hand, and same-named overrides of the account file, the udev rule, the D-Bus policy, the polkit action and the pacman hook. Left behind, one would change the next install, since `/etc` comes before `/usr` (owner, 2026-11-11: "Removing everything is better than keeping some stuff"; [`FILES.md`](../../../packaging/FILES.md)). An automated test installs and uninstalls in a throwaway system and requires it to end exactly as it started. Only these outlast the uninstall:

- old journal lines stay until the journal rotates them (they can't be deleted without deleting everyone's logs);
- a core dump of an OpenDeepCool program that crashed stays until systemd's cleanup removes it, after two weeks by default (systemd's tmpfiles rule for `/var/lib/systemd/coredump`, read 2026-10-27; found at the Phase 11 review's cross-check);
- pacman's own log and cache;
- shadow-utils' backups of the account files (`/etc/passwd-` and the like), which `userdel` writes as the files were just before the account went, so they keep the `opendeepcool` lines until the next change to any account (found by the Phase 11 package test);
- users' home folders, which Arch's package guidelines keep packages out of: OpenDeepCool's programs write nothing there, and what a user makes there stays theirs;
- software an administrator installs in `/usr/local`, such as the development copy, which `odc-dev teardown` removes.

**Finished app**

| Item | Path | Why | Removed by |
|---|---|---|---|
| The settings app, `opendeepcool` | `/usr/bin/` | The app | `pacman -R` |
| The service (`opendeepcoold`), the sound helper (`opendeepcool-audio`, Phase 9), the one-shot helper (`odc-gpu-rank`) and the Start at boot switch's program (`opendeepcool-boot`, Phase 11) | `/usr/lib/opendeepcool/`, off `PATH` (Arch package guidelines: "Use `/usr/lib/$pkgname/`") | Programs users don't run themselves | `pacman -R` |
| System user and group | `/usr/lib/sysusers.d/opendeepcool.conf` | The unprivileged account the display service runs as | `pacman -R` removes the file; the removal script deletes the account and group |
| udev rule | `/usr/lib/udev/rules.d/70-opendeepcool.rules` | LP360 access for the service's group, plus the group's read access to the CPU power counters, the package zones' `energy_uj` (Phase 6) | `pacman -R`. systemd's pacman hook reloads udev, but udev keeps a node's group and mode once no rule sets them, so the reload ends neither access: the removal script gives each of the cooler's hidraw nodes still in the group back to the kernel's root:root 0600 (found by the Phase 12 Arch review, 2026-11-26; done since 2026-12-07), and the power counters' group back to root with the group's read taken away (found 2026-11-10), both before the account and the group go. A node an administrator's own rule gave another group stays as it is |
| systemd system unit | `/usr/lib/systemd/system/opendeepcool.service`; enabled only when the user turns OpenDeepCool on, which makes `/etc/systemd/system/multi-user.target.wants/opendeepcool.service` (owner, 2026-11-10) | Starts the display service at boot | The removal script stops it and removes the enable link (`systemctl disable`); `pacman -R` removes the unit |
| GPU-rank unit | `/usr/lib/systemd/system/opendeepcool-gpu-rank.service` (one-shot, runs as the service's account; pulled in by the display service, never enabled on its own) | Ranks the GPUs, dedicated before integrated, when no ranking exists (Phase 6) | `pacman -R` |
| PipeWire's tools | the `pipewire-audio` package, as a dependency (Phase 11's package) | Provides `pw-record`, which the sound helper runs to take the default output's sound (`pacman -Qo /usr/bin/pw-record`, read 2026-11-06) | `pacman -Rs`, if nothing else needs it |
| Audio helper | `/usr/lib/systemd/user/opendeepcool-audio.service`; enabled for every user only when the user turns OpenDeepCool on, which makes `/etc/systemd/user/default.target.wants/opendeepcool-audio.service` (owner, 2026-11-10) | Music audio from the active session, only while a Music mode is shown | The removal script removes the enable link (`systemctl --global disable`); `pacman -R` removes the unit; a running helper exits by itself once its program is gone |
| pacman hook | `/usr/share/libalpm/hooks/opendeepcool-restart.hook` (owner, 2026-11-10) | On upgrade, restarts a running service on the new binary through the systemd package's `systemd-hook restart`, as openssh does. Nothing starts at install, and no pacman step reaches into users' sessions | `pacman -R` |
| polkit policy | `/usr/share/polkit-1/actions/io.github.dtmarangoni.OpenDeepCool1.policy` (Phase 7) | Lets the user at the PC use OpenDeepCool: actions `use`, `change-settings` and `feed-audio`, each for the active local session only, and each owned by the service's account, so the service may ask polkit about its callers (owner, 2026-10-29); from Phase 11, `start-at-boot`, the switch's program under `pkexec`, picked by its path, for the active local session with the administrator's password at every change (owner, 2026-11-10); from Phase 11a, two actions, `start-at-boot-on` and `start-at-boot-off`, picked by the program's path and its argument (`on` or `off`), so the password prompt says "Automatically start the cooler service at boot." or "Disable automatic cooler service start at boot." (owner, 2026-11-19) | `pacman -R` |
| D-Bus policy | `/usr/share/dbus-1/system.d/io.github.dtmarangoni.OpenDeepCool1.conf` (Phase 7) | Lets the service's account own its bus name, everyone call its main interface (each call is checked with polkit), and no one else send it a method call | `pacman -R` |
| Desktop entry and icon | `/usr/share/applications/io.github.dtmarangoni.OpenDeepCool.desktop` and `/usr/share/icons/hicolor/scalable/apps/io.github.dtmarangoni.OpenDeepCool.svg`, from `packaging/applications/` and `packaging/icons/` (Phase 10) | Launch from the app menu, on Omarchy or any desktop | `pacman -R` |
| License | `/usr/share/licenses/opendeepcool/LICENSE`, in its own folder `/usr/share/licenses/opendeepcool/`, from the repository's `LICENSE` (Phase 11) | The program's MIT license, which the PKGBUILD names (`license=('MIT')`) and its `package()` installs. Each license a package names must have "a corresponding entry in `/usr/share/licenses/`", and MIT is a license family whose every instance "requires a separate license file", which the package provides "as if it was a custom license", in `/usr/share/licenses/pkgname` (Arch Wiki, PKGBUILD, `license`; Arch package guidelines, Directories: `/usr/share/licenses/pkg`, "Application licenses"; read 2026-12-16) | `pacman -R` |
| Settings file | `/var/lib/opendeepcool/`, the service's state directory | One set of choices for the whole PC | The removal script |
| GPU ranking | `/var/lib/opendeepcool/gpu-rank.json`, in the service's state directory | Each GPU's kind, written once by the GPU-rank helper; the service deletes it when the GPUs change, after clearing the user's choice (Phase 6; owner, 2026-11-04) | The removal script |
| Logs | System journal | Diagnostics | journald rotation |

**Development and research only (never shipped)**

| Item | Where | Notes |
|---|---|---|
| Rust toolchain | mise (already installed) | Build only |
| Wine 11.20 (11.17 in Phase 1), winetricks | Already installed | Phases 1–3 |
| weston | Installed by the owner, 2026-10-25 | Headless display for the settings app's UI tests (Phase 10), whose own demo client `weston-simple-shm` the end-to-end run also starts in it; not installed or removed by OpenDeepCool. The tests' private accessibility bus uses at-spi2-core's registry and dbus's `dbus-daemon`, both already installed with GTK and the system |
| arch-install-scripts | Installed by the owner, 2026-10-25 | `pacstrap -N` and `arch-chroot -N` build and enter the throwaway, rootless container for the install and uninstall tests (Phase 11); not installed or removed by OpenDeepCool |
| clang | Installed 2026-10-29 with the owner's OK (approved 2026-10-28) by `pacman -S clang`, which also installs `clang-libs`, `llvm`, `llvm-lit` and `compiler-rt` | libclang for `odc-bindings`, which regenerates the GPU helper's kernel structures from the kernel headers. Nothing else needs it: the build, the tests, CI and the package use the committed file. Not installed or removed by OpenDeepCool |
| namcap, shellcheck | Installed by the owner, 2026-11-10, with their dependencies: four small Python packages for namcap, the Haskell runtime and libraries for shellcheck | Phase 11's checks of the PKGBUILD, the built package and the install script; CI runs both in its Arch container too. Not installed or removed by OpenDeepCool |
| Wine prefix for DeepCreative | `research/wine/` in the project (git-ignored) | Kept as a spare until `v1.0.0` is released, after the alpha and the beta, in case research is needed again; then deleted with all DeepCreative material (owner, 2026-10-23 and 2026-10-27) |
| Extracted DeepCreative files and captures | `research/` in the project (git-ignored) | Never committed; deleted once `v1.0.0` is released (owner, 2026-10-27) |
| Board sensor driver loaded by hand | Kernel, until the next reboot | Loaded with `sudo` when a research task needs it (first on 2026-10-22) |
| lm-sensors setup from the detection (Phase 6 Task 10) | Made 2026-10-29 with the owner's OK by `pkexec target/debug/odc-sensors-detect`: `sensors-detect --auto` wrote `/etc/conf.d/lm_sensors` (no `/etc/modprobe.d/lm_sensors.conf`), enabled `lm_sensors.service` (`/etc/systemd/system/multi-user.target.wants/lm_sensors.service`) and started it. The detection's record is `/var/lib/opendeepcool-detect/sensors-detect.json`, in its root-only folder | Loads the board's sensor-chip driver at every boot. **Undone**: the old Phase 11 package was removed with `pacman -R` before the Phase 11a package went on (plan D7), and its removal script deleted only what the record said this run created and disabled the service only if it wasn't enabled before (Phase 11's package test proves it). Checked 2026-11-24: the service is disabled and not running, `/etc/conf.d/lm_sensors` and the record folder are gone. The package built from Phase 11a on has no detection (owner, 2026-11-18) |
| Temporary access to the LP360 device node | ACL granted by the owner with `sudo setfacl` for a research session | Gone at reboot or re-plug; first granted 2026-10-22 |
| Group `opendeepcool` (dev copy) | `/etc/sysusers.d/opendeepcool.conf`, a copy of `packaging/sysusers/opendeepcool.conf` (`g opendeepcool -` until Phase 7, then `u! opendeepcool`, the service's locked account and its group), applied with `systemd-sysusers`; first installed by hand on 2026-10-24 with the owner's OK, now installed by `odc-dev setup` and removed by `odc-dev teardown` | Lets the unattended tests reach the cooler without root (AGENTS.md rule 3). `odc-dev teardown` removes it before the Phase 11 package is installed, because a file in `/etc` hides the packaged one of the same name in `/usr/lib`; the package itself never touches it (owner, 2026-11-10) |
| udev rule (dev copy) | `/etc/udev/rules.d/70-opendeepcool.rules`, a copy of `packaging/udev/70-opendeepcool.rules`: the LP360's hidraw node (`3633:000c`) gets group `opendeepcool`, mode `0660`, and from Phase 6 the CPU's package energy counters (`energy_uj` of the RAPL package zones) become readable by the group; first installed by hand on 2026-10-24, now installed by `odc-dev setup` and removed by `odc-dev teardown`, which also gives the cooler's hidraw nodes still in the group back to the kernel's root:root 0600 before the account and the group go (since 2026-12-07; the test access, which keeps the package's group, leaves them), and the counters' group back to root with the group's read taken away | The rule the product ships, proven on the cooler: it followed the cooler to a new hidraw number after a reconnect. Same Phase 11 note as above |
| Reconnect rule (dev only, from Phase 5) | `/etc/udev/rules.d/71-opendeepcool-dev-reconnect.rules`, a copy of `tools/dev/reconnect.rules`: the LP360's USB `authorized` switch becomes writable by group `opendeepcool`; installed by `odc-dev setup`, removed by `odc-dev teardown`, which also resets the switch to `root:root 0644` | Lets the unattended reconnect test switch the cooler's USB connection off and on (owner, 2026-10-24). Never packaged |
| The owner's account in group `opendeepcool` | `/etc/group`; first added by hand on 2026-10-24, now added by `odc-dev setup` and removed by `odc-dev teardown` | Development only: tests and research tools run as the owner. The finished app never adds a person to the group. Accepted on the development PC (owner, 2026-10-27; solution review P5-04): every process of the owner's session can then write to the cooler, switch its USB connection off (the dev reconnect rule), and from Phase 6 read the CPU power counter, the side channel (CVE-2020-8694) the kernel closed for unprivileged users |
| Dev copy of the display service (from Phase 7) | binaries `/usr/local/libexec/opendeepcool-dev/opendeepcoold` and `…/odc-gpu-rank`, the service's and the GPU-rank helper's (owner, 2026-10-29); units `/etc/systemd/system/opendeepcool.service`, enabled at boot (`/etc/systemd/system/multi-user.target.wants/opendeepcool.service`), and `/etc/systemd/system/opendeepcool-gpu-rank.service`, which it pulls in while no ranking exists, with a drop-in `/etc/systemd/system/opendeepcool-gpu-rank.service.d/dev.conf` pointing it at the dev build; the service account (`u! opendeepcool` in the sysusers file above, UID chosen by `systemd-sysusers`); D-Bus policy `/etc/dbus-1/system.d/io.github.dtmarangoni.OpenDeepCool1.conf`; polkit actions `/etc/polkit-1/actions/io.github.dtmarangoni.OpenDeepCool1.policy`, after which polkit is reloaded; the folders it creates where missing, removed by the teardown when empty: `/usr/local/libexec`, `/usr/local/libexec/opendeepcool-dev`, both `.service.d` folders, `/etc/dbus-1`, `/etc/dbus-1/system.d` and `/etc/polkit-1/actions`; the saved data in `/var/lib/opendeepcool/` (`settings.toml`, `gpu-rank.json` and the dev recording `dev-frames.log`, which the teardown removes file by file); drop-in `/etc/systemd/system/opendeepcool.service.d/dev.conf` that starts it with `--dev`, which adds a test session with a readings override and a release of the cooler for the direct checks (owner, 2026-10-29), and records the first frames after each start and every frame while a test session is held (tests only; owner, 2026-10-27, solution review P7-07, P7-16). The override's D-Bus interface sits at its own object path, and every call checks that the caller is in group `opendeepcool`, besides the D-Bus policy and polkit (owner, 2026-10-26) | The real service must run on the owner's PC from the MVP on, to test boot, sandbox, device access, D-Bus and polkit unattended. The sandbox hides home folders, so the binary can't run from the repository |
| Dev copy of the sound helper (from Phase 9) | binary `/usr/local/libexec/opendeepcool-dev/opendeepcool-audio`; user unit `/etc/systemd/user/opendeepcool-audio.service`, a copy of `packaging/systemd-user/opendeepcool-audio.service`, with a drop-in `/etc/systemd/user/opendeepcool-audio.service.d/dev.conf` pointing it at the dev build; enabled for every user by `systemctl --global enable` (`/etc/systemd/user/default.target.wants/opendeepcool-audio.service`); the folder `/etc/systemd/user` where missing. `odc-dev setup` installs it and restarts it in the session that ran setup; `odc-dev teardown` stops it there and removes what the manifest lists | Development only: the Music modes on the owner's PC take the session's sound as the finished app's helper will |
| Dev copy of the settings app (from Phase 10) | binary `/usr/local/libexec/opendeepcool-dev/opendeepcool`; launcher entry `/usr/local/share/applications/io.github.dtmarangoni.OpenDeepCool.desktop`, the package's entry with `Exec` naming the dev binary; icon `/usr/local/share/icons/hicolor/scalable/apps/io.github.dtmarangoni.OpenDeepCool.svg`; the folders it creates where missing, removed by the teardown when empty: `/usr/local/share/applications`, `/usr/local/share/icons`, `…/icons/hicolor`, `…/hicolor/scalable` and `…/scalable/apps`. No desktop or icon cache is written by the setup (Phase 10 decisions log D82); the system's desktop-database hook may write `mimeinfo.cache` into the applications folder after a package operation, and the teardown removes it when it is all that is left there (owner, 2026-11-17). `odc-dev teardown` removes what the manifest lists | Development only: the owner opens the app being built from the launcher, as the package's will be |
| Test access after the package (from Phase 11) | The owner's account in the package's group `opendeepcool`, and `/etc/udev/rules.d/71-opendeepcool-dev-reconnect.rules`; installed by `odc-dev setup --test-access` with the owner's OK, and recorded in the dev manifest | The teardown before the package install removes the dev copy, its test access included, but the full parity run and later test runs need the dev interface, the recording and the reconnect switch (owner, 2026-10-27). It takes effect at the next login. Undo: `odc-dev teardown`, which never deletes the package's group |
| Dev interface for a parity run (Phase 11 Task 9) | While `odc-e2e --dev-interface` runs, `/run/systemd/system/opendeepcool.service.d/odc-e2e.conf` (the packaged service started with `--dev`, the dev copy's `UMask` and `StateDirectoryMode`), and the dev recording `dev-frames.log` in the service's state directory | Lets the full unattended run reach the dev interface and the recording on the installed package. One `pkexec` step, approved by the owner at the start (owner, 2026-11-17), writes it and stays until the run ends or dies; then it removes the drop-in and the recording and restarts the service without `--dev`. A step killed outright leaves the drop-in in `/run`, which the next run reports and replaces, a reboot clears, and the package's removal script removes |
| Dev manifest | `/var/lib/opendeepcool-dev/manifest` | Written by the dev tool's setup (`odc-dev setup`): every file, account, group membership and enabled unit the dev setup created. `odc-dev teardown` removes exactly those. **Before the Phase 11 package is installed, the owner runs `odc-dev teardown`**, so no dev copy survives or hides a packaged file (owner, 2026-10-24). The package itself never looks for it (owner, 2026-11-10), which supersedes the package's install script running the same removal (2026-10-24, 2026-10-28). Since 2026-11-11 the uninstall removes every file under OpenDeepCool's names in `/etc` and `/run`, which would include a dev copy's, so the teardown before the install also keeps the two apart. **Returning to the dev copy** later: remove the package, then `odc-dev setup` builds and installs it again from the repository; nothing is saved in between (owner, 2026-11-11) |

---

## Decisions Log

| Decision | Choice | Alternatives | Rationale |
|---|---|---|---|
| Language | Rust, for the program, its tests and its tools: the expected-frame generator, the commit guard, the dev tool, the kernel-structure generator and the mockup generator. Other languages only where a tool requires its own format: git's one-line hook files, the PKGBUILD and its install script, CI's YAML, and the mockups' HTML, CSS and JS. `research/` stays local and is exempt | Python for the expected-frame generator (P3-01) and the mockups; shell for the guard and the dev scripts | Owner requirement. Owner, 2026-10-28: "If the project is made with Rust, all testing framework should be made using rust as well" |
| Source of truth for DeepCreative behaviour | Readable UI code + DeepCreative under Wine with the real cooler + owner checks | Windows VM; dual boot; Linux tools only | No Windows is available; a VM shows fake readings; Wine runs the real app against the real cooler on this PC |
| Wine or Proton | Plain Wine 11.17 (installed) | Proton / protontricks | Proton targets Steam games; kept as a fallback |
| Existing Linux projects | Learn the protocol from them; write our own code | Fork Nortank12/deepcool-digital-linux | They cover a small part, and copying their code brings GPL with it |
| License | MIT | GPL-3.0 | Owner decision |
| GUI toolkit | GTK4 (gtk4-rs) | Iced, Slint, egui, libadwaita | Omarchy already ships GTK4 and themes a Rust GTK4 app |
| Theme | Omarchy's current `colors.toml` read directly and followed live; OpenDeepCool's own default theme elsewhere; other desktops after v1 | An Omarchy template in each user's `~/.config` (the 2026-10-22 plan) | Owner, 2026-10-23: follow the system theme, run on other desktops, no per-user setup |
| Service model | systemd system service as a dedicated unprivileged user, sandboxed; an audio helper enabled for every user | User service in each desktop session (the 2026-10-22 choice); system service running as root | Owner, 2026-10-23: the hardware doesn't depend on who logs in, and per-user setup would be bad. A sandboxed unprivileged service has fewer rights than a user account, which is best practice |
| Creative Mode | Not part of OpenDeepCool, in any version | DeepCreative's image editor and modes 100 and 100 + n | Owner, 2026-10-25 |
| Hidden display settings and unused device reports | Not in v1; documented, never sent | Research them in Phase 3 | Owner decision 2026-10-22: out of scope for now, kept as a possible later feature |
| Lighting | Out of scope (OpenRGB) | Include it | Wired to the motherboard ARGB header |
| Music Mode spectrum | Imitate Winamp's classic analyser (whole audible range); DeepCreative's layout kept, plus peak dots (2026-10-25); Winamp's falloff stops and defaults for bars and peaks, both adjustable; at most 150 ms from sound to frame | Copy DeepCreative's analysis | Owner decision 2026-10-22: under Wine DeepCreative's columns cover only about 5–160 Hz and show a second pattern at half the frequency, which may be a Wine artefact; nobody remembers its behaviour on Windows |
| Settings app design | Our own design by a senior UI/UX designer agent; every DeepCreative feature reachable, its layout not copied | Mirror DeepCreative's pages, tabs and Combined/Separate options | Owner decision 2026-10-22: a modern, minimalist, fast app; DeepCreative's structure has unnecessary steps |
| Sensor architecture | Ports and adapters: display logic behind a readings port; a registry binds one source per metric from built-in driver rules | Display code reading sysfs directly; a user-editable rules file | Owner decision 2026-10-22: a driver change or new hardware must not touch display code; rules stay built in and tested |
| Hardware coverage | Any PC with an LP360 on Arch Linux or an Arch-based distribution that uses systemd: rules for the common CPU and GPU drivers; a driver without a rule leaves its metric unavailable | Only the owner's PC | Owner, 2026-10-23 |
| Rust version | The newest stable Rust, always: the workspace's `rust-version` and `mise.toml` follow it, and at the start of the alpha (Phase 13) they move to the latest stable that Arch's `rust` package also has, and are tested (1.100, moved 2026-12-16); the owner uses that build through the alpha, the beta and `v1.0.0` | The oldest compiler that builds (1.92, measured 2026-11-17: the highest `rust-version` a dependency declares), so that a derivative whose `rust` package lags can build it | Owner, 2026-11-17: "use newest Rust always in our app"; owner, 2026-12-16 (Phase 13 plan D12): never past Arch's `rust`, which makepkg builds with, and no move between the beta and `v1.0.0`, which would release an untested compiler change |
| Crash information | A manual report, and `opendeepcool --report`, which prints a ready bug report that the user reads and posts (version, the units' state, the journal's lines, the crash list; no host name, machine ID, user name or home path). Automatic sending isn't built | Option 1 only (the README's list); an opt-in automatic sender with its own server, policy and consent switch | Owner, 2026-11-17, after the Arch portability review's AP-09: Arch has no automatic crash reporter, a core dump holds the user's memory, and debugging is the developer's job |
| Target systems | Arch Linux and the Arch-based distributions that use Arch's packages and systemd. Omarchy is one of them; only the theme the app follows depends on it. The whole solution was reviewed against this on 2026-11-17 ([arch-portability review](../solution-reviews/arch-portability.review.md)) | Omarchy first, other systems later (the 2026-10-23 wording); Arch only; any distribution | Owner, 2026-11-17: "It should be build for Arch or any Arch based distro in general" |
| GPU | Only the GPU metrics the display shows. A dedicated GPU before an integrated one; a dropdown only when the PC has more than one GPU, starting on Automatic, which reads the dedicated one first; the choice kept across reboots until a GPU is added or removed (owner, 2026-11-04) | DeepCreative's GPU list on every PC; wider GPU monitoring | Owner, 2026-10-23: the cooler needs no GPU monitoring beyond its display |
| Who may use OpenDeepCool | Only the user of the active local session, without a password: reads, the preview and changes (polkit `allow_active` only); remote and inactive sessions can't use it, and nothing is broadcast | Remote and inactive sessions read only (owner, 2026-10-23, replaced); any local user; an admin password for every change | Owner, 2026-10-23: best practice for settings shared by the whole PC; owner, 2026-10-26: only the current logged-in user uses the service |
| Driver names in the repository | Allowed for every driver the rules cover (names, module names, sensor labels) in code, tests, packaging and spec; part models and other machine facts still banned. Nothing says which drivers the owner's PC uses: reports and docs name its devices by role, and the drivers stay in `docs/local/` | Naming only the owner's drivers | Owner decisions 2026-10-22 (the kernel doesn't standardise what each input means, so rules must name the driver; AGENTS.md rule 10 exception), 2026-10-23 (sensors work on any PC) and 2026-10-27 (overview review's cross-check: the drivers a PC uses reveal its parts' makes) |
| Metric shown by each mode | Always the metric the mode names (CPU as CPU, GPU as GPU), everywhere in the implementation | Copy DeepCreative's swaps | Owner decision 2026-10-22, after DeepCreative was found drawing the GPU temperature in Music Mode → Temperature + Spectrum → CPU in °F (mode 18) |
| Testing | Every combination tested automatically against expected frames, in four layers (unit, differential, integration, end to end); from Phase 5 on, no test needs a person (Testing Strategy). The whole cross runs in-process; on the real cooler, one example of each mode and of each test type | Owner checks every combination by hand; owner checks test patterns and samples (the 2026-10-22 choice); the whole cross on the real cooler every run | Owner requirements, 2026-10-22: by hand would mean hundreds of checks, repeated after every change; 2026-10-24: discovery needed the owner, implementation doesn't. Owner, 2026-10-26 (solution review OV-04): at the real 100 ms tick the whole cross would take days, and it repeats the in-process tests of the same code |
| Distribution | One PKGBUILD: an AUR package, and clone + `makepkg -si` from GitHub; both tested in a container | Official repositories directly (not possible: they need a Package Maintainer); a GitHub release with a prebuilt package; an install script without pacman | Owner, 2026-10-25 |
| Packaging guidelines | Arch's official guidelines decide every packaging and system-design choice, taking the most secure option they allow: nothing on at install; the service's programs in `/usr/lib/opendeepcool/`; every unit hardened; namcap's binary checks; signed tags; reproducible builds; a 0BSD license for the AUR copy | The earlier choices against Arch's convention: enabling at install, the package removing the dev copy, unsigned tags | Owner, 2026-11-10: "follows official Arch guidelines to stick with the best practices in terms of security, system design, system philosophy and maintainability"; "make it the most secure possible following Arch guidelines, Linux security best practices, software engineering security best practices". The Arch Wiki says a package's removal keeps the account it made on purpose, so that files the account made aren't left to a number a later account may get ([Users and groups](https://wiki.archlinux.org/title/Users_and_groups#Group_list), read 2026-12-07; the Phase 12 Arch review, ARL-09). The uninstall still deletes the account, the group and the saved data (owner, 2026-10-24, kept in plan D14, 2026-12-04), and leaves no such file: the removal script deletes the state folder before the account, the units' sandbox lets the account keep nothing else (`ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `RemoveIPC=yes`), and since 2026-12-07 the cooler's device node goes back to root before the group goes |
| Release stages | An alpha (`0.1.z`; `1.0.0-alpha.N` until 2026-11-11) for the owner's PC, then a beta (`0.9.z`; `1.0.0-beta.N` until 2026-11-11): both GitHub pre-releases, installed the GitHub way, each for one month and until every open bug is fixed with its test. Then `v1.0.0` on GitHub and, for the first time, the AUR. They form Phase 13. DeepCreative stays on the owner's PC until `v1.0.0` is released; then all of it is deleted | `v1.0.0` straight after the final validation, with DeepCreative deleted in the same phase (the Phase 11 plan); the beta, or both stages, on the AUR; the owner's call after a minimum period; the stages inside Phase 11 | Owner, 2026-10-27: v1 is raised from alpha to beta, then to release, and DeepCreative isn't needed after that. The AUR waits for the release |
| Version numbers | `0.1.z` for the alpha, `0.9.z` for the beta, `1.0.0` the first release: the same in `Cargo.toml`, the tags and the PKGBUILD's `pkgver`. The GitHub release says alpha or beta, marked as a pre-release (owner, 2026-11-11). Supersedes `1.0.0-alpha.N`, `1.0.0-beta.N` and `1.0.0`, with `pkgver` `1.0.0alpha.N` (Phase 11 review cross-check, 2026-10-27) | SemVer pre-release tags, written `1.0.0alpha.N` or, as Arch's package guidelines say for a hyphen, `1.0.0_alpha.N`; fixed ranges (0 to 0.8 alpha, 0.8 to 1.0 beta) | Owner, 2026-11-11: SemVer's own way for development before 1.0 ("Major version zero (0.y.z) is for initial development", semver.org; its FAQ: start at 0.1.0). pacman forbids hyphens in `pkgver` (PKGBUILD(5)), and `vercmp` ranks `1.0.0_alpha.1` above `1.0.0`, so the guideline's underscore would block the upgrade to `1.0.0` without an epoch; 0.y.z needs no translation anywhere. One minor version per stage keeps the numbers simple |
| Fresh install before releases | Before the alpha, the beta, `v1.0.0` and each later AUR release: on the owner's PC, uninstall everything, check nothing is left, install fresh, turn it on with the switch's own program (`opendeepcool-boot on`) and check the service is active; the settings are saved before and set again after, unattended | Only the container test and the install over the dev copy; once, before the beta | Owner, 2026-10-27 (solution review P11-09): only a real system shows that an uninstall leaves nothing and that a first install starts the service; owner, 2026-12-16 (Phase 13 plan D5, D6): the alpha's install is one too, and one password covers the whole check, so the switch's program stands in for the app's switch, which the owner uses daily |
| Release source | The PKGBUILD builds a published tag through git, checked by makepkg's checksum of the tag's files and by the tag's PGP signature (`?signed`, `validpgpkeys`), from one long-lived key the owner creates in Phase 13; a release candidate builds from a temporary copy pinned to the committed HEAD, never from uncommitted changes | GitHub's generated archive by checksum; unsigned tags (2026-10-27); an SSH signing key; one PKGBUILD that switches to the working tree | Owner, 2026-10-27 (solution review P11-06, P11-17): GitHub may change its archives' compression, with six months' notice (GitHub Docs). Owner, 2026-11-10: signed, as the Arch package guidelines ask ("wherever possible"); makepkg checks PGP signatures itself, while an SSH key would need custom code in the PKGBUILD |
| Test access after the package | On the development PC, after the package replaces the dev copy, one approved step puts the owner's account back in the package's group and restores the reconnect rule, recorded in the dev manifest; it works from the next login | Keep the dev copy's account, group and membership through the install | Owner, 2026-10-27: the full parity run needs the dev interface, the recording and the reconnect switch, and the install over the dev copy should still prove a first install |
| When the owner reviews the settings app | After Phase 11 is complete and before the releases start (Phase 13); its changes are made, tested and committed before the alpha is built | Now, before Phase 11's parity run; during the alpha's month, as fixes | Owner, 2026-11-17. The parity run and the package test run on the app as built in Phase 10; a change made afterwards re-runs `--only app` and, where the package changes, `--only package`, which are minutes, not the hour of the full run |
| Deep review before the releases | A phase of its own, Phase 12: seven specialist subagents in turn (architecture, security, Rust, Arch Linux, clean code, UI/UX, code review) review the whole project, each fixing and committing what it can justify; then the integration, the final validation and the handover. Releases becomes Phase 13; the completed phases' records keep the numbers they were written with. The checks that need the owner's password run once, at its end, on a package built from its final commit | Releases straight after Phase 11a; the reviews inside the alpha's month; each check on the real cooler before each commit, with a password every time | Owner, 2026-11-25 ([guideline](../final-deep-review-guideline.md); [solution review](../solution-reviews/phase-12-deep-review.review.md) P12-01 to P12-03) |
| Dev interface in the parity run | The packaged service gets `--dev` only while `odc-e2e --dev-interface` runs, from one `pkexec` step that the owner approves at the start and that stays for the whole run: it writes a runtime drop-in in `/run`, restarts the service, waits on a pipe of the run, and removes the drop-in and restarts the service without `--dev` when the pipe closes, however the run ended | A second `pkexec` step at the end (a password after an hour of unattended running, which may time out); a drop-in the owner's account can write (any process of the session could then change the unit); the dev copy beside the package (its `/etc` files would override the package's) | Owner, 2026-11-17: "One root step that stays". `pkexec` runs the program by `execv` and keeps its standard input (polkit `pkexec.c`, read 2026-11-17), and the owner's account can't signal a root process, so a killed run can't skip the cleanup |
| Audio helpers on upgrade and removal | No pacman step reaches into users' sessions. The helper exits when its program file is replaced or removed, and its unit's `Restart=on-failure` starts the new one after an upgrade | The upgrade and remove hooks reaching each logged-in user's manager (`systemctl --user --machine=<user>@.host`, 2026-10-27); documenting that an old helper runs until logout | Owner, 2026-10-27 (solution review P11-05, P11-20), then 2026-11-10: no Arch package reaches into user sessions, so the 2026-10-27 fallback, the helper exiting by itself, becomes the design |
| Service at install | Nothing is enabled or started at install. The user turns OpenDeepCool on once, with the settings app's Start at boot switch or the commands the install message prints; from then on it starts at every boot. Removing the package stops and disables it | Enabled at install by links the package ships and started by its own pacman hook (2026-10-25 and 2026-10-26); `systemctl enable --now` in the install script | Owner, 2026-11-10: Arch's convention, "does not enable most services on installation" (Arch Wiki, systemd), and `systemctl is-enabled` calls a unit enabled only by a link under `/usr/lib` "disabled". This supersedes the owner's choice of 2026-10-25, "the cooler must work with no extra step" |
| Turning OpenDeepCool on | The settings app's Start at boot switch runs a small root program of OpenDeepCool's through `pkexec`, under its own polkit action (`auth_admin` at every change; `on` or `off` only), with `pkexec --disable-internal-agent`, so a missing polkit agent fails at once; when a change doesn't happen, the app shows the terminal commands for that direction, with `systemctl --user start opendeepcool-audio.service` after the two to turn on, for this session's sound (owner, 2026-11-11). The switch is on only when both units are enabled and running, the sound helper in this session, so a stopped service shows as off, and a flip on starts what isn't running; no separate start button; when only the session's sound helper is missing, a flip on starts it without a password (owner, 2026-11-11); the install message also prints the two commands | Commands only; systemd's D-Bus API (no call for `--global`, and two password prompts); enabling the sound helper for the current user only | Owner, 2026-11-10: "Lots of apps do this, it seems nice", and it's still the Arch way, because the user chooses. A link in the user's home folder couldn't be removed at uninstall (rule 7) |
| Boot testing | None: no real, VM or container boots. Starting at boot is proven by the unit's enablement and the running service's start check | Five cold boots; a VM or container boot series | Owner, 2026-10-25 |
| Uninstall | Removes everything OpenDeepCool installed or created: files, the system user and group, udev rules, enabled units, permissions and settings, and every file an administrator made under its names in `/etc` and `/run` (owner, 2026-11-11), without a notice; proven by an automated test | Keep the account or the saved data; keep administrators' files, as pacman does, or name them in a notice | Owner, 2026-10-24; 2026-11-11 |
| Settings app ↔ service | D-Bus system bus (`zbus`), polkit by bus name; diagnostics through the journal and a D-Bus method, no command line | Unix socket with our own protocol and client tool | Owner, 2026-10-24: the standard for system services with polkit; usable with `busctl` before the app exists |
| Readings that change while text scrolls | Shown on the next frame, at the same scroll position | DeepCreative's way: finish the 21-column cycle with the old reading first | Owner, 2026-10-24: a new reading shouldn't wait up to 3 s |
| Value limits | No caps: every value drawn in full with DeepCreative's glyphs; a value too long for the static layout scrolls automatically, and in Music Mode only the value area scrolls. Every value is capped at 9999 everywhere in OpenDeepCool (cooler, app, D-Bus, journal): 10 000 and more are shown as `9999` (owner, 2026-10-25) | DeepCreative's caps (99 in static layouts, the last two digits from 1000 in scrolling ones); smaller redesigned glyphs | Owner, 2026-10-24: the caps are DeepCreative's own rules; smaller glyphs tried on the cooler were hard to read |
| Static alignment | One value centred, an odd spare column going on the left; two values both ending at column 14 (**superseded 2026-11-18 by "Centring on the cooler" below: a pair is centred as one block**) | DeepCreative's fixed columns (units in 6–8, symbol from 10) | Owner, 2026-10-24 |
| Mode names | Load, Temperature, Power, Music: short names, in code and in the app. The expected-frame files' titles use the app's names, `<group> · <option>` (owner, 2026-10-28) | DeepCreative's Load Mode, Temperature Guardian, Power Guardian, Music Mode | Owner, 2026-10-24: smaller and more elegant |
| Static or scrolling | Chosen by the value: static while every value is 99 or less, scrolling while one is 100 or more; no setting. One smooth movement: it stops only at the static picture's position, and a change never resets the position | DeepCreative's fixed layout per mode; a per-mode setting in the app (decided and dropped the same day) | Owner, 2026-10-24 |
| Temperature and Power warnings | Not in v1; after v1, once the limits that can damage hardware are researched | Thresholds in v1 | Owner, 2026-10-24: DeepCreative's Guardian modes only show values |
| Frame timing | One 100 ms tick: one frame, one scroll step, one animation step per tick | 104 ms frames (the median of DeepCreative's single gaps) | Owner, 2026-10-24: DeepCreative's long-run rate is 100.0 ms and its text moves one column per frame (protocol.md, display.md) |
| Values that can't be read | The cooler shows dashes in their place; the app disables every mode that shows a persistently unavailable metric, and every mode of a missing device | Draw 0 (as DeepCreative under Wine); blank; switch to a fallback mode | Owner, 2026-10-24: never a wrong number; the saved choice isn't changed behind the user's back |
| Development copy | The dev setup installs the service's files in administrator locations and keeps a manifest; teardown removes exactly what it lists, and runs before the package is installed; the package never touches the dev copy | Run the service from the repository; leave cleanup to the developer; the package's install script removing it (2026-10-24) | Owner, 2026-10-24; 2026-11-10: Arch's guidelines (pacman never deletes an administrator's files) |
| Service threads and supervision | One thread per job: the tick (no I/O), the cooler writer, the sensor reader, D-Bus, later the audio reader. A panic ends the process, and a lost bus connection ends it with an error line and a failure exit; a systemd watchdog, fed while the cooler writer, the sensor reader and the D-Bus side progress, the D-Bus side's own calls ending at a 5 s limit (both owner, 2026-12-04; Phase 12 plan D14); restarts back off and never give up | One engine thread doing the I/O; systemd's default restart limit | Owner, 2026-10-26 (solution review OV-03): a stalled USB write or a slow sensor must never stop the display, and a hang must end in a restart; owner, 2026-12-04: a hung D-Bus side too, while a polkit that doesn't answer gets a call refused (architecture review ARC-03), and a lost bus, an outside event, isn't handled as a bug with a core dump; panics stay for bugs (ARC-05) |
| Audio capture | Only while a Music mode is shown; the helper waits for events and doesn't run for system accounts | Capture whenever the active user is logged in; retry every 2 s | Owner, 2026-10-26 (solution review OV-05): no sound flows when nothing uses it |
| Users | One user at a time, on a PC with one seat; only the active user needs access to the cooler; no design for simultaneous users | Multi-seat and simultaneous active users | Owner, 2026-10-26: OpenDeepCool is for PCs, which have one user at a time |
| Audio source | Everything the PC plays on the default output, through its monitor, as DeepCreative does on Windows (its default output's loopback) | Only the streams tagged as music (PipeWire `media.role` Music), which the owner wanted to try (2026-10-26, solution review OV-06); the same with the output as a fallback | Owner, 2026-11-05, after Phase 9 Task 0: only Spotify of six common players tags its sound as music, so music in a browser would show nothing |
| Numbers drawn | Exact integer arithmetic on each source's whole-number units; no floating point between a sensor and a digit | Floating-point readings | Owner, 2026-10-26 (solution review OV-08): floating point can flip a rounding. An exact 57.5 % computed as `23/40 × 100` is 57.49999999999999 in doubles |
| Rounding | Every measurement rounds to the nearest whole number, halves up: usage, Memory Load, temperatures in °C, power, and °F, which is rounded once from the exact °C reading | DeepCreative's rules: round up for usage, temperature and power; for °F, round the °C up, convert, then drop the fraction | Owner, 2026-10-26: the nearest whole number is the closest to the reading |
| Dev test interface | Kept in the shipped binary, off unless started with `--dev`; its own object path; each call checks the caller is in group `opendeepcool`, besides the D-Bus policy and polkit | Left out of the shipped build by a cargo feature | Owner, 2026-10-26 (solution review OV-13): the final parity run then tests the binary that ships |
| D-Bus arguments | Checked against the service's own lists, with length limits; no path built from a caller's string | Checked for non-empty only | Owner, 2026-10-26 (solution review OV-14) |
| Standby | After every wake-up, a new conversation with the cooler (`03 08` before the next frame) and new reading intervals; monitor off or screen lock changes nothing | Nothing special: a device node that survives the sleep would get no `03 08` | Owner, 2026-10-26: when the PC comes back, OpenDeepCool must be back (solution reviews P3-04, P5-05, OV-19) |
| PRP documents | Kept in the repository under `docs/prp/` (the PRP store under `~/.prp/` links there) | PRP default store outside the repo | Owner wants the PRP documents in git |
| DeepCool material | Never committed; captures stay local | — | Copyright; the repository is public |
| Agent instructions | `AGENTS.md` is the single source; `CLAUDE.md` imports it (`@AGENTS.md`) and adds Claude-only notes; critical rules also enforced by a git pre-commit guard | `CLAUDE.md` only; two separate copies | Works for any coding agent, avoids drift between two copies, and follows Claude Code's documented import pattern. Instruction files are context, not enforcement, so the guard backs up the critical rules |
| Commit guard | From Phase 5: checks the identity git will record (`git var`) and rejects binary files outside an allow-list; a push-time check re-checks every commit and tag; CI checks every commit's identity and the tree for binary files. It's a Rust program, `tools/guard/`, which git's hook files start (owner, 2026-10-28) | The Phase 2 guard alone: the identity from `git config`, file types by extension, commits only | Owner, 2026-10-27 (solution review P2-01 to P2-03): identity overrides, rebases, merges and `--no-verify` slip past the Phase 2 guard (tested 2026-10-27) |
| Privacy beyond git | Rule 10 also covers tag messages, release notes, the AUR, issues and published pages. Outside queries never carry personal identifiers or the login and disk setup, but may name a part or driver when a task needs it | Git only; no machine fact in any outside query unless the owner asks | Owner, 2026-10-27 (solution review P2-04, P2-05): research needs part and driver names; personal identifiers never leave the PC |
| Merging a phase | Push the phase branch, wait until its CI run passes, then fast-forward `main` and push; no pull requests. In Phase 13, `main` also fast-forwards at each release, once CI passes (owner, 2026-12-16; Phase 13 plan D1) | Fast-forward without waiting for CI; pull requests | Owner, 2026-10-23 (no pull requests) and 2026-10-27 (solution review P2-07): `main` stays green without pull requests |
| Oracle generator | A Rust program in `tools/oracle/` from Phase 5, sharing no code with OpenDeepCool, with a regeneration check in the guard and CI. Before it replaces the Python generator, it rebuilds the committed frames byte for byte; the Python stays local, with DeepCreative's renderer and the capture checks | Local in `research/` until Phase 11; the Python generator committed (P3-01, until 2026-10-28) | Owner, 2026-10-27 (solution review P3-01, OV-07): the ground truth of every test needs history, review and more than one copy. Owner, 2026-10-28: in Rust, like the rest of the project |
| Parity checklist at 100 % | Each row says how OpenDeepCool meets it: `test`, `replaced` (pointing at OpenDeepCool's rows) or `device`; 100 % means every `test` row passes and every `replaced` row points at rows that pass | Every row passes as written | Owner, 2026-10-27 (solution review P3-06): rows written at the sign-off describe DeepCreative's rules, several of which OpenDeepCool replaces on purpose |
| Phase order | One phase at a time, 5 to 13 | Phases 5 and 6, and 8, 9 and 10, side by side in worktrees | Owner, 2026-10-27 (solution review P4-01): each plan builds on the one before |
| D-Bus contract | One committed document, `docs/spec/dbus.md`: the interfaces' XML and the state keys; a layer-3 test checks the service against it; frozen at `v1.0.0`, then a new interface for any change, an addition included (owner, 2026-12-16; Phase 13 plan D10) | A code comment in `odc-ipc` | Owner, 2026-10-27 (solution review P4-04): one description that a test keeps true |
| CI environment | Every CI job in the official `archlinux:base-devel` container from Phase 5; the weston tests behind their own cargo feature, outside `cargo test --workspace` and the package's `check()` | Ubuntu for most jobs, Arch for the UI and package jobs | Owner, 2026-10-27 (solution review P4-05): Arch is the only supported platform, with a current systemd and GTK |
| Cooler status | Connected, not found, found but the service can't open it, or a failed write: in the journal, the service state (`CoolerState`) and the app | Connected or disconnected only | Owner, 2026-10-27 (solution review P5-02): a permissions problem must not look like a missing cable |
| Dev setup | The dev tool (`odc-dev`, Rust since 2026-10-28) builds as the user; only its root step runs with `pkexec`, and it never builds | The whole setup under `pkexec` | Owner, 2026-10-27 (solution review P5-03): a build as root would run every dependency's build script as root |
| CI supply chain | Actions pinned to full commit hashes, a read-only token, `cargo deny check`; the pins are checked at each phase sign-off. No checkout keeps the token for the later steps (`persist-credentials: false`), and every cargo command that resolves the crates runs with `--locked` | Tags; Dependabot, which works through pull requests | Owner, 2026-10-27 (solution review P5-06, P5-07): no pull requests (owner, 2026-10-23); the checkouts and `--locked`: owner, 2026-12-04 (Phase 12 plan D14, Q7; security review SEC-12) |
| NVML in the service | Loaded only when the chosen GPU uses NVIDIA's driver; a test proves it never loads otherwise. In the service's sandbox, untested with NVML, a call outside the system-call filter fails instead of killing the service (`SystemCallErrorNumber=EPERM`, always set), and a library that can't be loaded or started gives its own message | A separate NVML reader process; `SystemCallErrorNumber=` tried like the optional sandbox settings | Owner, 2026-10-27 (solution review P6-06): proportionate for v1, on hardware nobody here can test. Owner, 2026-10-27 (overview review's cross-check): by default a filtered call kills the program (systemd.exec(5)), which on an NVIDIA PC would leave the cooler blank |
| A failed GPU kind query | The GPU is unknown and ranks after an integrated one, as the ranking rule says; the failure is logged and named in the GPU list | Rank it as dedicated | Owner, 2026-10-27 (solution review P6-07): keeps the ranking rule; the user can pick in the dropdown |
| Sources that appear late | Looked for again every 5 s for two minutes after start-up or a wake-up, then every 60 s; "no device" counts as lasting only after those two minutes | Bind once at start | Owner, 2026-10-27 (solution review P6-04): drivers can load after the service starts |
| Dev test session | On the dev copy, a test holds a session: other callers' changes are refused as busy, and the session, every override and the frame recording end when the test's connection leaves the bus | Overrides that last until the test clears them; recording every frame at all times | Owner, 2026-10-27 (solution review P7-07, P7-16): a killed test must not leave fake readings on the cooler, and the recording must not grow without end |
| AMD GPU power | Shown only for a GPU ranked dedicated; on an integrated one, or one of unknown kind, it's unavailable with the reason | Hidden only on a GPU ranked integrated | Owner, 2026-10-27 (solution review P8-06): an APU's reading includes the CPU, so a failed ranking must never show it as Gpu power (rule 11) |
| Settings from a newer build | Unknown fields are kept and written back unchanged; only a different `version` is rejected | Reject the file; drop the fields | Owner, 2026-10-27 (solution review P7-12): with an alpha and a beta, going back to an older build is plausible |
| GPU kernel structures | The GPU helper's ioctl structures are generated once by bindgen from the installed kernel headers and committed, with bindgen's layout tests; a dev tool, `odc-bindings`, regenerates them, and only it needs clang | Hand-written copies checked by compiling C (a rule 13 exception); bindgen at every build, which puts clang on CI and every AUR builder's PC | Owner, 2026-10-28: how Rust's crates for kernel interfaces do it (`linux-raw-sys`, `drm-sys`). bindgen's guide prefers generating at every build only to spare a file per target, and OpenDeepCool has one. No person copies a layout, and the package still builds with Rust alone |
| Dependency licences | MIT, Apache-2.0 and Unicode-3.0, plus ISC (`libloading`, which loads NVIDIA's libraries) and BSD-3-Clause (bindgen, in the dev tool only); `cargo deny check` enforces the list | The first three only | Owner, 2026-10-28: both are permissive and fit an MIT project |
| Two `syn` versions | `deny.toml` allows `syn` 2 beside `syn` 3, with one skip entry and its reason, removed once `nvml-wrapper` moves to `syn` 3 | Pinning serde 1.0.228 and an older zbus; another D-Bus library (dbus-rs over the C libdbus) | Owner, 2026-10-29: every current zbus release and serde's derive since 1.0.229 are built with `syn` 3, while `nvml-wrapper` 0.13, the latest, still needs `syn` 2. `syn` runs only while macros compile, so nothing of it reaches the binaries; pinning would hold back updates, security fixes included |
| GPU-rank helper in the dev copy | From Phase 7 the dev copy also installs the GPU-rank helper and its unit, so the service on the development PC reads real GPU kinds | Leaving it to Phase 8, or to the package (Phase 11) | Owner, 2026-10-29: without a ranking the development PC's GPU stays unranked, and its Gpu power would be withheld as "kind unknown" in Phase 8's real checks. The helper is unprivileged, and its unit gets tested now |
| A real-cooler run in each Load mode's commit | Each of Phase 7's Load mode commits runs `odc-e2e --only load`: the mode's examples drawn by the renderer and written straight to the cooler, compared frame for frame, before the service exists | Real-cooler runs only once the service exists | Owner, 2026-10-29: AGENTS.md rule 4 asks for the unattended run on the cooler in each mode's commit |
| Sharing the cooler with the dev service | The direct real-cooler checks (`--only device`, `--only display`, named `--only load` until 2026-11-05) hold a dev test session that releases the cooler: the service closes it and writes nothing until the session ends, then reconnects with `03 08` | Refusing while the service runs, which needs a password; running every check through the service only | Owner, 2026-10-29: the dev service drives the cooler from boot, and two writers would interleave. A killed check ends its session with its connection, so the service always takes the cooler back |
| polkit action owner | Every polkit action the service checks names the service's account as its owner (`org.freedesktop.policykit.owner`, `unix-user:opendeepcool`), so the service, which isn't root, may ask polkit about its callers | Running the service as root | Owner, 2026-10-29: polkit(8) lets only root, or an action's owner, ask whether a client of another user is authorized; without the owner every check fails (reproduced on 2026-10-29), and nothing could be changed or read over D-Bus |
| Stopping on SIGTERM | `opendeepcoold` catches SIGTERM with the `signal-hook` crate and stops cleanly: the bus name released, the dev recording flushed, the threads joined, exit status 0 | No handler, the kernel's default action | Owner, 2026-10-29: Rust's std can't catch signals and the workspace forbids unsafe code; `signal-hook` is the usual crate (tokio and smol's `async-signal` build on its registry), MIT OR Apache-2.0 |
| The D-Bus policy's catch-all deny | The service's D-Bus policy denies every method call it doesn't list (`send_type="method_call"`); signals pass as the system bus's default lets them | A blanket deny of everything sent to the service, as logind's own policy does | Owner, 2026-11-04: dbus-daemon(1) applies a `send_destination` rule to whoever owns the name, so a blanket deny could keep logind's broadcast `PrepareForSleep` from the service, and only a real suspend could show it; the sleep watcher already checks each signal's sender |
| Trying the optional sandbox settings | Phase 7 tries the eight optional settings (P7-09) together, and bisects only on a failure | One at a time (owner, 2026-10-27) | Owner, 2026-11-04: each try is an install through `pkexec`, so one at a time would take up to eight more password prompts; the report still lists each one dropped and why |
| Durations for the end-to-end run | The dev interface's `Durations()` hands the run each frame write's and each snapshot's duration since the test session began | A journal summary line; a field in the recording | Owner, 2026-11-04: testable on a private bus and needs no journal access; snapshot durations wouldn't fit the recording |
| Seeing the dev service take the cooler back | After a test session that released the cooler, the recording keeps the service's new `03 08` and its first frame | Checking `CoolerState` only | Owner, 2026-11-04: only the recording proves `03 08` came first |
| Scenario types an unattended run can't drive | The real-service run covers every scenario type D-Bus or the LP360's USB switch can drive; start-up through the start check; standby and a missed tick in-process only; another GPU only on a PC with two | Every scenario type in-process only | Owner, 2026-11-04: a restart needs root, a standby a real suspend, a missed tick a stall |
| The first readings in the journal | The service writes one Info line per start with its first snapshot's readings, exact, in the product too | The dev copy only | Owner, 2026-11-04: the start check compares the first frame with it, and it says what the display showed at boot |
| Errors from inside the service | `…Error.Failed` with the reason, for every failure inside the service (today a settings file it can't write) | zbus's generic `org.freedesktop.zbus.Error`, as Task 7 first built it; D-Bus's own `org.freedesktop.DBus.Error.Failed` | Owner, 2026-11-04: the settings app tells it apart from a lost connection by its name, and the name doesn't depend on the library. The D-Bus Specification names a service's errors in its own namespace (Error names, read 2026-11-04); zbus's derive can't give one error another namespace (zbus_macros 6.2.0), so D-Bus's own name would need hand-written code |
| The GPU choice when GPUs change | At start, a GPU added or removed since the ranking, or a chosen GPU that's gone, clears the user's choice, back to Automatic; the choice is saved, then the ranking deleted, and the helper ranks again at the next start. A GPU counts while its driver is bound, so a driver that doesn't load counts as a removal | Keep the choice for when its GPU is back, and never rank again once the user chose (owner, 2026-10-24); count every graphics device, driver or not | Owner, 2026-11-04: the automatic choice comes back whenever the hardware changes, and the user picks again if they want. Counting devices without a driver would need the settings or the ranking to record them |
| The direct real-cooler check for every mode | From Phase 8, `odc-e2e --only display` (Phase 7's `--only load`) writes each drawn mode's examples, drawn by `odc-render`, straight to the cooler, Temperature and Power included, and takes `--modes`; each mode's commit runs it and `--only service --modes <n>` | Keeping it Load-only, with modes 7–12 reaching the cooler only through the dev service; extending it under the old name | Owner, 2026-11-05: AGENTS.md runs the direct check before any commit that touches `odc-render`, which every Phase 8 mode commit does, and it tests the code just built even when the installed dev copy is older. The new name says what it shows |
| One scenario file per mode | The expected scenarios are `docs/spec/frames/scenarios/mode-0NN.txt`, one file per mode, named like the frame files; the commit guard's 2 MiB limit stays | One file per kind (`load.txt`, `temperature.txt`, `power.txt`, `music.txt`); exempting the frames folder from the limit; a higher limit everywhere | Owner, 2026-11-05: with modes 7–12 in both units, `load.txt` came to 2.87 MB and `temperature.txt` to 2.72 MB. Per mode the largest is 1.47 MB (mode 9), and the limit, one of the guard's defences against vendor files, isn't weakened |
| S23's refused mode | The scenarios' S23 asked for mode 24, refused as not in the mode table (superseded 2026-11-24: 24 is a mode since Phase 11a's emoji, and S23 refuses 17, the retired one, and 27), in place of a later phase's mode that isn't drawn yet | Mode 13, the next undrawn mode, moving with each Music commit until none is left | Owner, 2026-11-05: from Phase 9 every mode is drawn, so no mode stays "not yet available"; a mode outside the table stays refused during and after the phase, and the scenario files of modes 1–12 change once |
| Which players Phase 9's research measures | The installed players (mpv, Spotify, Chrome) are measured with `pw-dump`; VLC, Firefox and Chromium are answered from their source and PipeWire's documentation, marked not measured | Installing the three to measure them | Owner, 2026-11-05: nothing to install for a research task |
| Bass in the spectrum | The spec's 2048-sample window: a bass tone also lights its neighbour columns, and a 49 Hz tone reaches column 3 | 4096 samples, as the preview page, with sharper bass; bands starting higher than 40 Hz | Owner, 2026-11-05: 4096 samples would add about 21 ms of delay, past the 150 ms target, and the band edges stay as approved |
| The Dancer's expected frames | `mode-023.txt` holds each of the eleven poses in rotations 0–3, and the oracle reads them from `music.md`'s pictures | Pose 0 only, as first planned; poses drawn from a skeleton of joints and checked against the pictures | Owner, 2026-11-05: `dancer.txt` gives only pose numbers, so each pose the program types needs a frame to meet; the spec says its pictures are what counts, and gives no line rule for a skeleton |
| Peak dots while hidden | With the dots off, the peaks keep following the sound; turned back on, they show where they would have been | The peaks freeze while hidden and fall from there when shown again | Owner, 2026-11-05: one state machine, and the setting only decides drawing (`music.md` point 7) |
| The Dancer's reset tick | A reset restarts the Dancer, then that tick's rules run as on any tick: pose 0 unless the tick is a beat | Pose 0 on the reset tick whatever the sound, as the Phase 9 plan first worded it | Owner, 2026-11-05: as `music.md` already reads, and as `spectrum/dancer.txt` encodes |
| A peak fall change while a dot falls | On the first tick with the new stop, each peak falls on from where it is, from rest: *p₀* its level and *t* 0 (`music.md` point 6) | Point 6's formula with the new *g* over the whole fall so far, which moves a falling dot at once, back up when a slower stop is chosen | Owner, 2026-11-05: found by Phase 9 Task 2's property test; a change keeps the levels, as point 7 says |
| Sound that stops coming | While the sound is connected but no sample has arrived for 200 ms, the window counts as silence, and the bars and peaks fall at their sliders' rates | Keep analysing the last samples, so the bars hold their height until data flows again | Owner, 2026-11-05: never a stuck bar, as for samples out of range; the sliders still set how fast it falls (`music.md`, Spectrum: analysis) |
| A missed tick in Music | No frame, and nothing moves: no analysis, no bar or peak fall, no emoji loop step, no Dancer step | The state runs and only the frame is skipped | Owner, 2026-11-05: as S22 already reads for the value strip (`music.md` point 8) |
| The dev recording's clock | Each recorded frame is stamped with `CLOCK_MONOTONIC` itself, which `odc-e2e` reads too, so the Music delay is a frame's write time minus a burst's first sample's | ns since the recording began, which only the service knows the origin of | Owner, 2026-11-05: found in Phase 9 Task 5; Phase 7's timing run uses only differences, so it's unaffected |
| When Refresh and another GPU ask for their snapshot | The D-Bus side sends the sensor thread the new GPU and the snapshot request as the call arrives, so the answer is normally there by the next tick and the reset lands on the next frame, as `display.md` S25 and S26 say | Keep the engine asking at the tick that takes the call, which puts the reset a tick later on the real service, and change S25, S26 and their expected frames to match | Owner, 2026-11-06: found by Phase 9 Task 7's real run of mode 14, where an emoji's restart shows the tick; the static pictures of Phases 7–8 hid it, and the in-process replays answered at once |
| HTML companions of the plans | None: plans, reviews and reports are Markdown only, and the eight plan companions are deleted | A companion page beside each plan, regenerated with every plan change (owner, 2026-10-27) | Owner, 2026-11-06: not used; every text and diagram on them was already in the plans |
| Back to Automatic | `ChooseGpu("")` clears the user's choice; the app's GPU list starts with Automatic, the default, which reads the first GPU in the ranking | No way back once a GPU is chosen | Owner, 2026-11-04: as WirePlumber's `wpctl clear-default` forgets a saved default and goes back to its automatic choice (wpctl(1)); the D-Bus API Design Guidelines name the empty string as the usual null for strings, as `SetCoolerFanInput("", "", 0)` already does |
| The cooler's fans and pump, and the sensor detection | **Out of the product** (owner, 2026-11-18): no reading, no pickers, no speed control, and no board-sensor detection, which existed only to find the chip that measures them. OpenDeepCool covers only the DeepCool cooler's display; the CPU, GPU and RAM are read only for the display's values, and no other hardware is monitored or controlled. The facts on how to measure and show fans and pump are kept in `docs/spec/fans-and-pump.md` for a later version. **Note:** the completed phases' plans, reports and solution reviews, and the Phase 1 research, still describe fans, pump and the detection as they were built; they stay as written | Keep reading them in the app (owner, 2026-10-23); control them after v1; rewrite the completed phases' documents too | Owner, 2026-11-18, in the UI review ([Phase 11a plan](../plans/phase-11a-settings-app-ui-review.plan.md), D1, Tasks 2–6). Supersedes the decisions of 2026-10-22 and 2026-10-23 on fan inputs, fan control and the product scope, and the decisions of 2026-10-26 and 2026-10-27 on the sensor detection and its record |
| Centring on the cooler | **Two-value modes (4, 5, 6, 9, 12) are centred as one block**: the wider value by the single-value rule, the extra spare column on the left, the shorter value's last digit under the longer one's. **The Dancer stays as it is** (rows 3–14, every picture): it is already centred sideways by the odd-column rule (measured 2026-11-18). One-value modes and the Music spectrum don't change (built, Phase 11a Task 12) | Centre each value on its own; move the Dancer to rows 2–13 (shown to the owner, who kept it as it is) | Owner, 2026-11-18 ([Phase 11a plan](../plans/phase-11a-settings-app-ui-review.plan.md), D2 and D3, Task 12). Supersedes "Two values: both end at column 14" (2026-10-24). The cooler's frames change on purpose, so the differential tests against DeepCreative record these as differing by decision |
| Live tiles in the app | **Every mode tile shows its mode drawn with the live readings, all animating together** (built, Phase 11a Tasks 13 and 14). The Music and Dancer tiles show the live spectrum only while sound is already captured, that is while the cooler is in a Music mode, and a still sample otherwise. The sound is still captured only while a Music mode is shown. The tiles move in real time, with no pause control, and only while the window is on screen: a minimised window, or one on another workspace, costs nothing (owner, 2026-11-18) | Demo motion for the Music tiles; real sound captured whenever the window is open | Owner, 2026-11-18 ([Phase 11a plan](../plans/phase-11a-settings-app-ui-review.plan.md), D4 and D5, Tasks 13 and 14). Supersedes the Phase 10 design's fixed sample values and "the preview is the only thing that moves" |
| Settings app layout | The Display tab and the "Shown on the cooler now" line go; Configuration becomes a gear icon beside the close icon, with a back icon on its page; Refresh is an icon on the display page; the temperature unit moves to Configuration after Rotation; a Theme card comes first (use system theme; dark or light), both kept by the service for the whole PC, with OpenDeepCool's own theme designed by the designer with the UI/UX standards and Anthropic's Frontend Design guidelines; the window opens outside tiling at the size of its content (built, Phase 11a) | The Phase 10 design | Owner, 2026-11-18 ([Phase 11a plan](../plans/phase-11a-settings-app-ui-review.plan.md), Tasks 7–11). Supersedes "A configuration screen" (2026-10-25: the unit stays where the mode is chosen) and the Phase 10 default theme |

---

## Research Summary

**Market Context**

| Project | Language / license | LP360 coverage | Last activity |
|---|---|---|---|
| Nortank12/deepcool-digital-linux | Rust, GPL-3.0, CLI | "Partially supported": CPU/GPU usage, temperature and power as numbers (one or two values), rotation; documents the frame format | v0.11.0-alpha, 2026-08-31 (427 stars) |
| Blaster4385/deepcool-display-linux | Go + Wails GUI, GPL-2.0 | Custom patterns (CSV export), CPU temperature and usage | 2025-01-13 |
| TP-Di/bad-apple-lp360 | Python, no license | Plays a video on the display | 2026-02-28 |
| XusMochizuki/DeepCool-LP360-RustDriver | — | Empty repository | 2026-04-30 |

Other projects (philling-dev/deepcool-digital-linux, RahnRazamai/deepcool_digital_dart, Algorithm0/deepcool-digital-info) target DeepCool digital devices. Their LP360 coverage wasn't checked.

**DeepCreative 1.2.14** (static analysis of the owner's installer on 2026-10-22; nothing was executed)

- **Packaging**: an NSIS 3.04 installer wrapping an Electron 23.3.13 app (Chrome 110). The UI is Vue, and USB goes through `node-hid`.
- **LP360 page** (readable UI code):
  - modes: Load Mode, Temperature Guardian, Power Guardian, Music Mode, and Creative Mode, which OpenDeepCool doesn't take
  - Music Mode variants: emoji animation + spectrum, temperature + spectrum, usage + spectrum
  - layouts: Full Screen / Split Screen, Combined / Separate display
  - metrics: CPU temperature, GPU temperature, CPU usage, GPU usage, RAM used
  - settings: screen rotation, rotating screen, CPU Fan I/O, Pump I/O
  - stored settings: `screenStatus`, `screenBrightness`, `screenRotate`, `noLoadScreen`, `rgbOptical`, `gyroStatus`
  - custom emoji save, import and export
  - spectrum data from an FFT
- **LP360 device card**: shows CPU temperature, CPU fan speed and pump speed.
- **Main process**: frame drawing and USB writes live in the main process, which ships as V8 bytecode (`out/main/index.jsc`). Function names are visible (`generateNumberMatrix`, `rotateMatrix`, `handleMusicMode`, `emojis`), but the logic is not.
- **Electron fuses**: Node inspector arguments and `NODE_OPTIONS` are honoured, and ASAR integrity isn't enforced. Instrumenting the app at runtime is therefore possible.
- **Bundled helpers**:
  - a sensor bridge service that includes HWiNFO's library
  - a fan-control helper using PawnIO, which sets motherboard and hub fan speeds according to the developer notes shipped inside the app
  - a display service
  - nssm, a Windows service manager
- **Sensor path** (strings and logs, 2026-10-22):
  - the sensor bridge serves readings to the app over a local named pipe and polls its HWiNFO worker every 1000 ms;
  - the main process receives them as sensor-snapshot events, and its strings include normalized metric names such as CPU Temperature, CPU Usage, CPU Power, Gpu temperature, Gpu usage, Gpu power, Memory Load and Memory Used;
  - the bridge has a built-in fake backend (its readings unverified), and the main process has a `SENSOR_THRESHOLDS` entry (purpose unverified).

**Hardware & system**

- **The owner's PC**: board, sensor drivers, CPU, GPU and OS are recorded in `docs/local/machine.md`. That file is local only and never committed.
- **LP360**: USB `3633:000c` "DeepCool LP-Series".
- **Wiring** (LP240/LP360 manual, pp. 16–17):
  - fans → 4-pin CPU_FAN/CPU_OPT
  - pump → AIO_PUMP/W_PUMP (or CPU_FAN/CPU_OPT)
  - 3-pin 5V/D/GND lighting plug → motherboard ARGB header
  - display → internal 9-pin USB 2.0 header
- **Omarchy theme**:
  - `~/.local/state/omarchy/current/theme/colors.toml` holds the semantic colours and the light/dark `mode`
  - templates in `~/.config/omarchy/themed/*.tpl` are rendered on every theme change

---

*Generated: 2026-10-22*
*Status: in use; the owner's decisions are dated in the text, and the phase table records progress*
