# D-Bus interface

The contract between OpenDeepCool's display service and its clients: the settings app (Phase 10), the tests, and `busctl` for anyone who wants to look. It's OpenDeepCool's own; DeepCreative's window talks to its own main process instead. The crate `odc-ipc` holds the same names, state keys and members, and its tests check this document against them; the service's tests check its introspection against the XML below (Phase 7 plan, Tasks 4 and 7; owner, 2026-10-27, solution review P4-04).

Later phases change this document in the same commit as their code, and `settings.md`'s "What the settings app must offer" with it, so the settings app's design follows. From `v1.0.0` it's frozen: an incompatible change gets a new interface, `…OpenDeepCool2`, next to this one (owner, 2026-10-24).

## Names

| What | Name |
|---|---|
| Bus name, on the system bus | `io.github.dtmarangoni.OpenDeepCool1` |
| Main interface | `io.github.dtmarangoni.OpenDeepCool1`, at `/io/github/dtmarangoni/OpenDeepCool1` |
| Dev interface, only when the service starts with `--dev` | `io.github.dtmarangoni.OpenDeepCool1.Dev`, at `/io/github/dtmarangoni/OpenDeepCool1/Dev` |
| polkit action for every read | `io.github.dtmarangoni.OpenDeepCool1.use` |
| polkit action for every change, `Refresh()` included | `io.github.dtmarangoni.OpenDeepCool1.change-settings` |
| polkit action for `AttachAudio()`, the session's helper handing the service its sound (Phase 9) | `io.github.dtmarangoni.OpenDeepCool1.feed-audio` |
| Error names | `io.github.dtmarangoni.OpenDeepCool1.Error.<name>` |

The names start with the project's public address, its GitHub repository, as the D-Bus specification asks of a name's owner; the `1` is the interface's major version (owner, 2026-10-24).

## Who may call

- **Every call is checked with polkit**, reads and changes alike, and every action is granted to the active local session only: `allow_active` yes, `allow_inactive` no, `allow_any` no. No remote or inactive session reads or changes anything, or feeds the service sound (owner, 2026-10-26). polkit is asked before anything else, so a caller it refuses gets `NotAuthorized` from every method and learns nothing of the state, not even whether a Music mode is shown (Phase 12 security review, SEC-03).
- **A check polkit doesn't answer within 5 s is a refusal:** the caller gets `NotAuthorized`, as from any refusal, and a warning in the journal says that polkit didn't answer. Each D-Bus call the service makes itself ends at that limit, so a polkit that stops answering never leaves a caller, or the service, waiting for good (owner, 2026-12-04; Phase 12 plan D14).
- **Refused calls in the journal** (owner, 2026-12-04; Phase 12 plan D14, Q5): a refused call's line names the call, the caller's unique bus name, its Unix user from `GetConnectionCredentials` (`unknown` when the bus doesn't give one) and the reason, as a notice, or a warning when the polkit check failed or got no answer. The service writes the first refusal of each user, then at most one line a minute for that user, which counts the refusals it left out, takes the most severe of their levels and ends with the last one's own line, so the journal still says why. A user counts once, however many connections it opens; the callers whose user the bus doesn't give count as one, and past 64 users every further one counts with the others, so neither the lines nor the service's memory grow with the callers. A user with nothing left out in the minute after its last line starts again with a line of its own.
- **Sound** (Phase 9): `AttachAudio()` is checked for `feed-audio`, and the attached caller is checked again every second. When it no longer passes, when its connection leaves the bus, when a newer authorized caller attaches, or when the display leaves the Music modes, the service closes the pipe and the spectrum hears silence. The journal names each attach by the caller's Unix user and PID from `GetConnectionCredentials`, and each close with its reason, never with any sound (owner, 2026-10-27; solution review P9-11).
- **No D-Bus properties.** Anyone may read a property through `org.freedesktop.DBus.Properties`, and `PropertiesChanged` reaches every local process. The state is read with `GetState()` instead, and changes come as `StateChanged`, a signal addressed to each watcher alone.
- **Watchers:** `Watch()` registers the caller for `StateChanged`, and `WatchFrames()` for `Frame` and `Levels`, and for the `Readings` key of `StateChanged` (Phase 10; Phase 11a Task 13); a caller doing both counts once, at most 8 per Unix user and 32 in all. A watcher is dropped on `Unwatch()`, or when its connection leaves the bus. Each one is checked again every second: one that isn't the active local session any more gets nothing until it passes again, then the whole state in one `StateChanged`.
- **Arguments** are compared only with what the service found itself: a GPU must be listed in `Gpus`. A string over its limit (64 bytes) is refused before any lookup, and no file path is ever built from a caller's string (owner, 2026-10-26).
- **The dev interface** exists only when the service starts with `--dev`, at its own object path. Its calls pass three checks: the D-Bus policy lets only group `opendeepcool` send to its path; each method checks the caller's `UnixGroupIDs` from `GetConnectionCredentials`, a missing list meaning no; and polkit's `change-settings` (owner, 2026-10-26).

## Main interface

```xml
<node>
  <interface name="io.github.dtmarangoni.OpenDeepCool1">
    <method name="SetMode">
      <arg name="mode" type="u" direction="in"/>
    </method>
    <method name="RotateScreen"/>
    <method name="SetRotation">
      <arg name="rotation" type="y" direction="in"/>
    </method>
    <method name="SetTemperatureUnit">
      <arg name="unit" type="s" direction="in"/>
    </method>
    <method name="ChooseGpu">
      <arg name="pci" type="s" direction="in"/>
    </method>
    <method name="Refresh"/>
    <method name="AttachAudio">
      <arg name="pipe" type="h" direction="out"/>
    </method>
    <method name="SetMusicPeaks">
      <arg name="peaks" type="b" direction="in"/>
    </method>
    <method name="SetMusicBarFall">
      <arg name="stop" type="s" direction="in"/>
    </method>
    <method name="SetMusicPeakFall">
      <arg name="stop" type="s" direction="in"/>
    </method>
    <method name="SetUseSystemTheme">
      <arg name="system" type="b" direction="in"/>
    </method>
    <method name="SetDarkTheme">
      <arg name="dark" type="b" direction="in"/>
    </method>
    <method name="SetWindowOpacity">
      <arg name="opacity" type="s" direction="in"/>
    </method>
    <method name="SetWindowCorners">
      <arg name="corners" type="s" direction="in"/>
    </method>
    <method name="GetState">
      <arg name="state" type="a{sv}" direction="out"/>
    </method>
    <method name="Watch"/>
    <method name="Unwatch"/>
    <method name="WatchFrames"/>
    <method name="UnwatchFrames"/>
    <method name="Diagnostics">
      <arg name="metrics" type="a(sss)" direction="out"/>
    </method>
    <signal name="StateChanged">
      <arg name="changes" type="a{sv}"/>
    </signal>
    <signal name="Frame">
      <arg name="pixels" type="ay"/>
    </signal>
    <signal name="Levels">
      <arg name="levels" type="ad"/>
    </signal>
  </interface>
</node>
```

| Member | polkit action | What it does | Errors |
|---|---|---|---|
| `SetMode(u)` | `change-settings` | Shows mode *u* from its home, on the next frame | `NotAuthorized`, `InvalidArgument`, `NotYetAvailable`, `ModeUnavailable`, `Failed` |
| `RotateScreen()` | `change-settings` | One press of Rotate Screen: a quarter turn clockwise, 3 wrapping to 0 ([settings.md](settings.md)) | `NotAuthorized`, `Failed` |
| `SetRotation(y)` | `change-settings` | Rotation 0–3 | `NotAuthorized`, `InvalidArgument`, `Failed` |
| `SetTemperatureUnit(s)` | `change-settings` | `celsius` or `fahrenheit`; in a mode without a temperature it's only saved | `NotAuthorized`, `InvalidArgument`, `Failed` |
| `ChooseGpu(s)` | `change-settings` | The GPU at a PCI address listed in `Gpus`, or empty for Automatic, which reads the first in `Gpus` (owner, 2026-11-04) | `NotAuthorized`, `InvalidArgument`, `Failed` |
| `Refresh()` | `change-settings` | Fresh readings at once, and the picture from home; nothing is saved | `NotAuthorized` |
| `AttachAudio() → h` | `feed-audio` | Only while a Music mode (13–16 or 18–26) is shown: the write end of a new pipe, which the service reads raw `f32` stereo frames from, 48 000 a second, in the machine's byte order (little-endian on x86_64, the only platform OpenDeepCool supports), as `pw-record --raw --format f32 --channels 2` writes them. It replaces an earlier caller's pipe, which the service closes. The pipe closes as **Sound** above says; the caller sees `EPIPE` | `AudioNotWanted`, `NotAuthorized`, `Failed` |
| `SetMusicPeaks(b)` | `change-settings` | The peak dots on or off ([music.md](music.md#opendeepcools-spectrum-precisely) point 7); never a reset, and in a mode without a spectrum only saved | `NotAuthorized`, `Failed` |
| `SetMusicBarFall(s)`, `SetMusicPeakFall(s)` | `change-settings` | The bars' or the peaks' fall: `slower`, `slow`, `moderate`, `fast` or `faster` (point 4); never a reset, and in a mode without a spectrum only saved | `NotAuthorized`, `InvalidArgument`, `Failed` |
| `SetUseSystemTheme(b)` | `change-settings` | Whether the settings app follows the system's theme (an Omarchy theme if there is one, else the system's dark or light preference) or OpenDeepCool's own; a setting of the whole PC (owner, 2026-11-18, UI review D6). The service only stores it, never interprets a theme, and touches neither the cooler nor the picture | `NotAuthorized`, `Failed` |
| `SetDarkTheme(b)` | `change-settings` | OpenDeepCool's own theme dark (`true`) or light (`false`), used when the system's theme isn't followed or can't be found; stored the same way | `NotAuthorized`, `Failed` |
| `SetWindowOpacity(s)` | `change-settings` | How see-through OpenDeepCool's own theme draws the window: `opaque`, `transparent` or `glassy`, Omarchy's own words for its Window Opacity (owner, 2026-11-22, Phase 11a Task 49); stored the same way, never interpreted by the service: the app draws it. A word that isn't one of the three, or is over 64 bytes, is refused | `NotAuthorized`, `InvalidArgument`, `Failed` |
| `SetWindowCorners(s)` | `change-settings` | Sharp (`sharp`) or rounded (`rounded`) corners of OpenDeepCool's own theme's window and what is in it, Omarchy's words for its Window Corners; stored the same way. Any other word, or one over 64 bytes, is refused | `NotAuthorized`, `InvalidArgument`, `Failed` |
| `GetState() → a{sv}` | `use` | The whole state ([State](#state)) | `NotAuthorized` |
| `Watch()`, `Unwatch()` | `use` | Starts or stops `StateChanged` for this caller; a second `Watch()` changes nothing | `NotAuthorized`, `TooManyWatchers` |
| `WatchFrames()`, `UnwatchFrames()` | `use` | Starts or stops `Frame`, `Levels` and the `Readings` key of `StateChanged` for this caller (Phase 10; Phase 11a Task 13); a second `WatchFrames()` changes nothing | `NotAuthorized`, `TooManyWatchers` |
| `Diagnostics() → a(sss)` | `use` | One entry per metric, in the order of [sensors.md](sensors.md)'s Metrics: its name as the spec writes it (`CPU Temperature`), its source as the service describes it, empty when none is bound, and its state, `ok` while it has a value, otherwise the one-line reason (`no device found`) (owner, 2026-10-29) | `NotAuthorized` |
| `StateChanged(a{sv})` | `use`, checked every second | The keys that changed; the whole state after a watcher passes its check again | — |
| `Frame(ay)` | `use`, checked every second | The frame the engine drew, rotation included, each time it changes: 196 bytes, each 0 or 1, row by row from the top left. It's every frame drawn, whether or not the cooler got it, so a client keeps the picture while the cooler is away. Sent to each frame watcher alone, only while there is one | — |
| `Levels(ad)` | `use`, checked every second | The 14 column levels of the spectrum, each 0 to 1, left to right, that the engine analysed for the frame of the same tick (`music.md`, OpenDeepCool's spectrum, points 1 to 3), once per tick (100 ms) while a Music mode, 13–16 or 18–26, is shown **and** a helper's sound is attached (`AudioConnected`); never otherwise, so an app that gets none shows its still sample. Every value is finite and within 0 to 1 (the service checks before it sends). Sent to each frame watcher alone, only while there is one. It shows nothing more than the `Frame`'s spectrum rows and the Dancer already do (Phase 11a Task 13) | — |

Choosing what is already set succeeds and changes nothing: nothing is saved, sent to the display or signalled.

## State

`GetState()` returns every key; `StateChanged` sends the keys that changed. A client ignores keys it doesn't know, so later phases add keys with their meaning here.

| Key | Type | Meaning |
|---|---|---|
| `Mode` | `u` | The mode shown |
| `Rotation` | `y` | 0–3, quarter turns clockwise |
| `TemperatureUnit` | `s` | `celsius` or `fahrenheit` |
| `CoolerConnected` | `b` | Whether the last frame reached the cooler |
| `CoolerState` | `s` | `connected`, `not-found`, `no-access` or `write-failed`, from the last write (owner, 2026-10-27; solution review P5-02, P7-14); on the dev copy also `released`, while a test holds the cooler (owner, 2026-10-29) |
| `AvailableModes` | `au` | The modes the service draws whose every metric can be read on this PC |
| `UnavailableReasons` | `a{us}` | Each mode left out of `AvailableModes`, with a one-line reason |
| `Gpus` | `a(sssqqb)` | Each GPU, best first: PCI address, driver, and kind, `dedicated`, `integrated`, `unknown` or `query-failed`, the last ranked as unknown (owner, 2026-10-27; solution review P6-07); its PCI vendor and device ID, 0 when sysfs gives none, for the system's PCI ID list; and whether its driver has a reading rule ([sensors.md](sensors.md)) (Phase 10) |
| `ChosenGpu` | `s` | The PCI address the user chose, empty for Automatic; the service clears it at start when a GPU was added or removed ([sensors.md](sensors.md#gpu-choice)) |
| `GpuInUse` | `s` | The PCI address of the GPU the readings come from: the chosen one, or with Automatic the first in `Gpus`; empty when there's no GPU (Phase 10) |
| `MusicPeaks` | `b` | Whether the spectrum's peak dots are drawn (Phase 9) |
| `MusicBarFall` | `s` | The bars' fall: `slower`, `slow`, `moderate`, `fast` or `faster` |
| `MusicPeakFall` | `s` | The peaks' fall, the same five stops |
| `Readings` | `a{s(xt)}` | Each metric that has a value now, by the name the spec gives it (`CPU Temperature`, `CPU Usage`, `CPU Power`, `Gpu temperature`, `Gpu usage`, `Gpu power`, `Memory Load`; the order of [sensors.md](sensors.md)'s Metrics, as `Diagnostics` writes them), as the exact fraction the display rounds from: the numerator `x` and the denominator `t`, never a floating-point number ([display.md](display.md#values)). A metric with no value is left out, and the app draws it as dashes, as the cooler does. They are the readings the engine drew its frame from, so with the dev copy's override, the override's. They change at most once a second, so `StateChanged` sends this key **only to a watcher that also watches frames** (`WatchFrames()`), as the settings app does; `GetState()` returns it to any caller. Both calls need `use`, as `WatchFrames()` does, so it gives a caller nothing a frame watcher can't have (Phase 11a Task 13) |
| `UseSystemTheme` | `b` | Whether the app follows the system's theme (default `true`; Phase 11a Task 10) |
| `DarkTheme` | `b` | Whether OpenDeepCool's own theme is the dark one (default `true`) |
| `WindowOpacity` | `s` | `opaque`, `transparent` or `glassy`: how see-through OpenDeepCool's own theme draws the window (default `opaque`; Phase 11a Task 49) |
| `WindowCorners` | `s` | `sharp` or `rounded`: the corners of OpenDeepCool's own theme's window (default `rounded`) |
| `AudioConnected` | `b` | Whether the session's sound comes in: a helper's pipe is attached |
| `AudioWanted` | `b` | Whether the service takes sound: true exactly while a Music mode, 13–16 or 18–26, is shown (owner, 2026-10-26), so the session's helper captures only then |

## Errors

| Name | When |
|---|---|
| `…Error.NotAuthorized` | polkit refused the caller, its check failed, or it didn't answer within 5 s; `Watch()` and `WatchFrames()` when the bus doesn't give the caller's Unix user, by which the watchers are counted; a call without a sender, a header field the message bus controls (D-Bus Specification, Header Fields, read 2026-12-07). On the dev interface also a caller outside the service's group, and a call that needs the test session while nobody holds it |
| `…Error.ModeUnavailable` | The mode's metrics can't be read on this PC; the text gives the reason |
| `…Error.NotYetAvailable` | A mode this version of the service does not draw yet. Every mode is drawn since Phase 9, so the service never gives it now; the name stays in the contract for a client that talks to another version |
| `…Error.InvalidArgument` | An argument outside what the service found or allows, or over its length limit |
| `…Error.TooManyWatchers` | The caller's user already has 8 watchers, or there are 32 in all |
| `…Error.Busy` | The dev copy only: a test session holds the service ("a test is running on this dev copy") |
| `…Error.AudioNotWanted` | `AttachAudio()` while the display shows no Music mode (owner, 2026-10-26) |
| `…Error.Failed` | A failure inside the service, such as a settings file it can't write; the text gives the reason (owner, 2026-11-04) |

A call that fails inside the service changes nothing. Its own line in the journal names the call and its caller, and counts within each user's limit (Who may call). When the service can't save the settings, or can't make `AttachAudio()`'s pipe or start the thread that reads it, it also writes an error line each time, outside that limit. The service never answers with zbus's own `org.freedesktop.zbus.Error`: a client tells such a failure from a lost connection by its name, and the name doesn't depend on the library (D-Bus Specification, Error names: a service names its errors in its own namespace, read 2026-11-04).

## Dev interface

Only when the service starts with `--dev`, which only the dev copy's drop-in passes; the packaged unit never does (owner, 2026-10-26; solution review OV-13).

```xml
<node>
  <interface name="io.github.dtmarangoni.OpenDeepCool1.Dev">
    <method name="OverrideReadings">
      <arg name="values" type="a{s(xt)}" direction="in"/>
      <arg name="unavailable" type="a{ss}" direction="in"/>
      <arg name="tick" type="t" direction="out"/>
    </method>
    <method name="OverrideAudio">
      <arg name="pipe" type="h" direction="in"/>
    </method>
    <method name="ClearOverride"/>
    <method name="BeginTest"/>
    <method name="EndTest"/>
    <method name="ReleaseCooler"/>
    <method name="Durations">
      <arg name="writes" type="at" direction="out"/>
      <arg name="snapshots" type="at" direction="out"/>
    </method>
  </interface>
</node>
```

| Member | What it does |
|---|---|
| `OverrideReadings(a{s(xt)}, a{ss}) → t` | Exact values (metric → numerator and denominator) and unavailable metrics with their reasons replace the sensor thread's snapshots from the next tick on, whose number it returns (rules below). It needs the test session |
| `OverrideAudio(h)` | Raw `f32` stereo frames from this pipe's read end, in `AttachAudio()`'s format, replace the session's sound in the engine's window, in every mode, until `ClearOverride()` or the end of the session; an end of file is silence. A helper attached meanwhile stays attached and read, unheard. It needs the test session (Phase 9 plan, Task 3) |
| `ClearOverride()` | Back to the real readings and the session's sound. It needs the test session |
| `BeginTest()`, `EndTest()` | The test session: while one caller holds it, every change from any other caller gets `Busy` (`AttachAudio()` isn't a change), and the frame recording runs. It ends, with every override and the recording, on `EndTest()` or when the holder's connection leaves the bus (owner, 2026-10-27; solution review P7-16). `BeginTest()` from the holder again succeeds and changes nothing |
| `ReleaseCooler()` | The session's holder only: the service closes the cooler and writes nothing until the session ends, then starts a new conversation, `03 08` first, so the direct checks share the cooler with the running dev service (owner, 2026-10-29). The recording keeps that `03 08` and the frame after it, then stops, so a test sees the service take the cooler back (owner, 2026-11-04) |
| `Durations() → (at, at)` | Each frame write's and each snapshot's duration in µs since the session began, oldest first, the newest 100 000 of each, for the end-to-end run's timings (owner, 2026-11-04). It needs the test session |

A call that needs the test session (`OverrideReadings`, `OverrideAudio`, `ClearOverride`, `ReleaseCooler`, `Durations`, `EndTest`) from a caller who doesn't hold it gets `Busy` while another caller holds the session, and `NotAuthorized` ("call BeginTest() first") while nobody does (owner, 2026-10-29).

`OverrideReadings` (owner, 2026-10-29):

- It takes all seven metrics, each in exactly one of its two maps, by the names [sensors.md](sensors.md) gives them (`CPU Temperature` …). A metric missing, given twice or unknown, or a denominator of 0, gets `InvalidArgument`.
- An unavailable metric's reason is one of these kinds, which the service treats as it treats the reading itself ([settings.md](settings.md), Availability): `no-rule`, `no-device`, `permission-denied`, `read-failed`, `not-yet`, `integrated-gpu-power`, `unknown-gpu-kind`, `driver-updated`, `library-failed`. Any other text gets `InvalidArgument`. So a test can make a mode unavailable for good (`no-rule`) or only draw dashes (`read-failed`).
- It applies from the next tick, whose number it returns. Real snapshots still answer `Refresh`, carrying the override's values.
