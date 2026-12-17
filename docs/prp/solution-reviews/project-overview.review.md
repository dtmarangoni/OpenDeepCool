# Solution review: the whole of OpenDeepCool v1

**Review ID:** `project-overview`
**Kind:** solution review, done after the plans and before implementation ([README](README.md))
**Reviewed:** 2026-10-26, at commit `3ec34b7` (Phase 4 complete; Phases 5–11 planned, nothing implemented)
**Inputs:** the [PRD](../prds/opendeepcool-lp360.prd.md); the plans of Phases 3 and 5–11; the reports of Phases 3 and 4; [`docs/spec/`](../../spec/); [`docs/design/settings-app.md`](../../design/settings-app.md); [`docs/research/phase1-wine-spike.md`](../../research/phase1-wine-spike.md); `AGENTS.md`, `CLAUDE.md`, `README.md`, `.githooks/`, `.gitignore`, `mise.toml`
**Status:** cross-check done (2026-10-27). Every finding has an outcome and every question is answered; see [Cross-check outcomes](#cross-check-outcomes).
- **Order** (owner, 2026-10-26): OV-01 to OV-14 first, on 2026-10-26. Then the phase reviews, Phase 1 to 11, which settled most of the rest through the phase findings behind them. Then this overview, for what was still open.
- **OV-06's sound source**, the last open part, was decided on 2026-11-05 after Phase 9 Task 0: the default output's monitor.
- **Found at the cross-check:** four gaps no finding covered, two PRD questions the plans had already answered, and documents that lagged behind the decisions ([below](#found-at-the-cross-check-2026-10-27)). The reviews' Outcome lines win over the PRD, the plans and the spec (owner, 2026-10-27). [Entry points after the cross-check](#entry-points-after-the-cross-check-2026-10-27) lists each entry point as decided; AGENTS.md rule 5 uses it for refusal tests.

The phase reviews go deeper on each point: [Phase 1](phase-1-wine-reference-spike.review.md), [2](phase-2-repository-bootstrap.review.md), [3](phase-3-functionality-protocol-spec.review.md), [4](phase-4-implementation-plans.review.md), [5](phase-5-device-protocol-core.review.md), [6](phase-6-sensors.review.md), [7](phase-7-service-settings-load-mode.review.md), [8](phase-8-temperature-power.review.md), [9](phase-9-music.review.md), [10](phase-10-settings-app.review.md), [11](phase-11-packaging-final-validation.review.md).

## Verdict

The solution is well designed for its size. Its strongest parts are the evidence discipline (every fact labelled or marked unverified), a pure and exhaustively tested drawing core, a type that makes undocumented USB messages impossible, a sandboxed unprivileged system service, and a rootless install test. None of the findings needs a change of direction.

Four things should be fixed in the plans before the phases that carry them are implemented:

1. **Root trusts files the service account can change** (OV-01, High). Two root programs, the sensor-detection one-shot and the package's removal script, read and write a record inside `/var/lib/opendeepcool`, a directory systemd hands to the `opendeepcool` account. A compromised display service could then make root clobber or delete files. The fix is a root-only directory for root's records, plus strict validation.
2. **The package starts the service too early** (OV-02, High). pacman runs `post_install` before its post-transaction hooks, which create the account, load the D-Bus policy and the udev rule. `systemctl enable --now` inside `post_install` therefore starts a service whose user doesn't exist yet. Whether the restarts catch up before systemd's start limit gives up depends on timing, so on a fresh install the cooler can stay blank until the next boot.
3. **The display can stop while the service still looks healthy** (OV-03, High). A panic in the engine thread leaves the process, and so the unit, alive; a USB write can block for up to 5 s on the tick thread; and the default start limit gives up after 5 failed starts in 10 s. A watchdog, `panic = "abort"`, a separate device-I/O thread and a backoff restart policy close this.
4. **The real-hardware test plan has no time budget** (OV-04, Medium–High). By this review's estimate, the "whole cross on the real cooler, every time" rule adds up to days per full run once all 23 modes exist. It needs a measured budget and an owner decision on tiers before Phase 7's run becomes the template.

The other findings are hardening, coherence between plans, and smaller correctness traps, such as rounding up floating-point values (OV-08), which show up as off-by-one digits on the cooler.

## How this review was done

- Every document in the inputs list was read in full. Cross-references between plans were followed to their targets.
- External facts behind a finding were checked against primary sources on 2026-10-26 (listed in [Sources](#sources)). Anything not checked is marked **unverified**.
- The review describes risks and recommends changes. It doesn't decide: every recommendation that changes scope, a rule or an owner decision is listed under [Questions for the owner](#questions-for-the-owner).
- Machine facts stay in `docs/local/` (AGENTS.md rule 10); this review names none.

### Severity scale

| Severity | Meaning |
|---|---|
| Critical | Exploitable as designed, or a core promise fails with no workaround. None found |
| High | A privilege boundary can be crossed, or a core promise (display from boot, clean install) fails in a likely case. Fix in the plan before its phase is implemented |
| Medium | A realistic failure, privacy, performance or maintainability risk. Fix in the phase's plan |
| Low | Hardening, hygiene or a rare edge case |
| Note | An observation; no action needed |

## The solution in one picture

```mermaid
flowchart LR
  subgraph session["Each user's session"]
    APP["Settings app (GTK4)<br/>user"]
    AUD["Audio helper + pw-record<br/>user unit, every user"]
  end
  subgraph system["System, from boot"]
    SVC["Display service opendeepcoold<br/>User=opendeepcool, sandboxed"]
    RANK["GPU-rank one-shot<br/>User=opendeepcool, unsafe FFI,<br/>DRM / NVIDIA nodes"]
    DET["Sensor-detection one-shot<br/>root: sensors-detect --auto"]
    LMS["lm_sensors.service<br/>root: loads drivers"]
  end
  BUS[["System bus<br/>D-Bus policy + polkit"]]
  STATE[("/var/lib/opendeepcool<br/>owned by opendeepcool")]
  DEV[("LP360 hidraw node<br/>group opendeepcool")]
  SYS[("sysfs, procfs<br/>RAPL energy: group read")]
  PKG["Package scriptlets<br/>root"]
  APP <-->|methods, properties, Frame signal| BUS
  AUD -->|AttachAudio| BUS
  BUS <--> SVC
  AUD -. "pipe: raw f32 audio" .-> SVC
  SVC --> DEV
  SVC --> SYS
  SVC <--> STATE
  RANK --> STATE
  DET <-->|"record (OV-01)"| STATE
  PKG -->|"post_remove reads record (OV-01)"| STATE
  DET --> LMS
```

### Components, privileges and inputs

| Component | Runs as | Privileges beyond a plain account | Untrusted inputs | Phase |
|---|---|---|---|---|
| Display service `opendeepcoold` | `opendeepcool`, systemd sandbox | write to the LP360 node; read of the RAPL package counters; owns the bus name | D-Bus calls from any local user; the audio pipe; its own state files | 5–10 |
| GPU-rank one-shot | `opendeepcool` | DRM render nodes, NVIDIA nodes; the only `unsafe` code | sysfs | 6 |
| Sensor detection | **root** | everything; runs `sensors-detect --auto` | its record in the service-owned state directory (OV-01) | 6 |
| `lm_sensors.service` | root | loads kernel modules at every boot | `/etc/conf.d/lm_sensors` | 6 (enabled by detection) |
| Audio helper | each user | none | the service's pipe; PipeWire | 9 |
| Settings app | each user | none | D-Bus replies; the user's own theme files; `pci.ids` | 10 |
| Package scriptlets | **root** | everything | the dev manifest; the detection record (OV-01) | 11 |
| Dev setup scripts (development only) | **root** through `pkexec` | everything | the repository's working tree; from Phase 7 they also build it (P5-03) | 5–10 |

## What the solution does well

These are worth keeping as the plans change:

- **Evidence discipline.** The spec labels every fact with its evidence or marks it unverified, and plans cite primary sources with dates. This review could check most claims quickly because of it.
- **Rule 9 by construction.** `Report` has no public constructor from bytes (Phase 5), so only the start-up command and frames can reach the cooler. A `compile_fail` test keeps it that way.
- **A pure, exhaustively testable core.** `picture` + `Marquee` (Phase 7) and `analyse` + `Spectrum` + `Dancer` (Phase 9) have no clock and no I/O, so every scenario runs as a unit test. The oracle is generated independently, so Rust output is never compared with Rust output.
- **Ports and adapters for sensors**, with rules as data and fake sysfs trees for drivers the owner's PC doesn't have (Phase 6).
- **Least privilege by default.** The service is a sandboxed system user rather than root or a user service. `unsafe` FFI and render-node access are isolated in a short-lived helper. CPU power is opened to one group instead of to everyone (CVE-2020-8694).
- **polkit with the `system-bus-name` subject** for every change: the race-free way for D-Bus callers. The app asks the service whether it may change settings, so there's one authority.
- **Absolute-deadline timing.** The 100 ms tick is on the monotonic clock, and a late frame doesn't shift the next ones. The engine and the D-Bus side communicate through a channel, so a slow polkit check can't delay a frame.
- **Clean lifecycle as a requirement.** A manifest for the dev copy, a record of what detection created, and a rootless install-and-uninstall test that compares the whole root.
- **Privacy guard.** A commit guard backs up rule 10 with the owner's own list of sensitive values, which stays local.

## Architecture assessment

### Structure and layering

The crate split follows concerns cleanly: `odc-protocol` (pure), `odc-device` (I/O behind `DisplayPort`), `odc-sensors` (behind `Readings`), `odc-render` (pure), `odc-ipc` (the contract), `odc-service`, `odc-app`, plus test-only crates (`odc-testkit`, `odc-e2e`, `odc-ui-e2e`, `odc-pkg-test`) and two helpers. Dependencies point inward to the pure crates. The app reuses `odc-render` for its tiles instead of keeping a second copy. That's sound.

Two structural points to watch:

- **The D-Bus contract has no single home** (OV-20). It's described in an `odc-ipc` doc comment (Phase 7), in `settings.md` and in the design document. It also changes shape in Phases 9 and 10 under the same `…OpenDeepCool1` name. That's fine before a release, but it needs one committed description that a test compares with what the service actually serves, frozen at v1.0.0.
- **The oracle generator lives outside the repository** (OV-07). Every expected frame, dash case, scenario file and spectrum file is produced by local scripts in the git-ignored `research/` folder. Phases 7–9 extend those scripts, and Phase 11 Task 8 commits them only at the very end, in the same task that cleans out the rest of `research/`. Until then the project's ground truth depends on one unversioned copy.

### Processes, threads and timing

- **Service:** one engine thread (tick, readings, drawing, device write), zbus's executor thread for D-Bus, and in Phase 9 an audio reader thread. Shared state is a channel in one direction and an `Arc<RwLock<Status>>` in the other. This is simple and correct.
- **The weak spot is the engine thread doing blocking I/O** (OV-03). Two calls on that thread can block:
  - The USB write. A hidraw write on a USB HID device with an interrupt-OUT endpoint goes through `usbhid_output_report`, which calls `usb_interrupt_msg(…, USB_CTRL_SET_TIMEOUT)`, and that constant is 5000 ms (kernel source). The tick thread can therefore stall for up to 5 s per frame on a misbehaving device.
  - Sensor reads. Some drivers answer slowly (firmware queries, SMBus chips), and NVML runs in-process (P6-06).
- **No liveness supervision** (OV-03). If the engine thread panics, the process lives on through the D-Bus thread, `systemctl` reports the unit as active, and the cooler goes blank after about 10 s. The plans use panics for programming errors (for example out-of-range `Frame` indexes), so this path is reachable by any bug.

### State and persistence

- Settings are a versioned TOML file written only by the service, atomically. That's good; add an `fsync` of the directory after the rename, and decide the policy for unknown fields (P7-12).
- `gpu-rank.json` is written by the unprivileged helper as the same account. That's fine.
- `sensors-detect.json` is written and read by root in the service-owned directory, and read again by root at uninstall: see OV-01.
- The dev recording `dev-frames.log` has no size limit (OV-21).

### Interfaces

- **D-Bus:** names follow the specification's reversed-domain and major-version advice; reads are open and changes are polkit-checked. Gaps:
  - input validation is "non-empty" only for fan inputs and the GPU (OV-14);
  - the `.Dev` interface ships in the product binary, gated by a switch, a bus policy and polkit (OV-13);
  - the `Frame` signal is broadcast to the whole bus (OV-06).
- **Audio pipe:** a pipe the service creates, whose write end is passed to an authorized caller. That's a good shape. Samples need sanitizing (P9-03).
- **Files the app reads:** the user's own theme files, so a mistake only harms that user's own app; colour values should still be validated before they're written into CSS (P10-05).

### Testing architecture

Four layers with an independent oracle, and fakes for every port, is the right design. Three systemic gaps:

- **Real-hardware duration** (OV-04, below).
- **Environment drift** between CI (Ubuntu), the UI tests (an Arch container), the pre-commit guard (the owner's PC) and the PKGBUILD's `check()` (any user's PC) (OV-10).
- **Untestable-by-design areas aren't named as such:** NVIDIA (OV-15), the service actually starting after install (P11-09), suspend and resume (OV-19), and parity rows that describe the cooler's own behaviour (P11-16).

### Lifecycle and packaging

One PKGBUILD, enable at install (an owner decision against Arch's convention), removal of everything including the account, and a rootless container test. The design is coherent, but the ordering of scriptlets against pacman's hooks is wrong (OV-02). Upgrades aren't specified (OV-18), and the source archive isn't authenticated (OV-16).

## Security assessment

### Threat model used

- **Assets:** the integrity of root-owned files; the cooler (only documented messages, rule 9); the privacy of the active user's sound; the integrity of the shared settings; the privacy of the owner in a public repository.
- **Actors:**
  - local users in active, inactive and remote sessions;
  - any process in the active session;
  - a display service compromised through one of its inputs;
  - the supply chain (crates, GitHub Actions, the AUR source);
  - an AUR user's PC, which isn't the owner's.
- **Entry points:** D-Bus methods and signals; the audio pipe; sysfs and procfs (kernel-trusted); state files; package scriptlets; dev scripts run through `pkexec`.

### Findings in short

- **Privilege boundaries.** The service account can't escalate except through OV-01. The RAPL group read deliberately gives the service account the power side channel that CVE-2020-8694 closed for everyone, and only to that account: an accepted, documented trade-off (P6-08).
- **D-Bus.** Policy rules must always pair `send_interface` with `send_destination`, because the interface field of a message is optional (dbus-daemon(1)). Authorization for the dev interface shouldn't rest on the bus policy alone (OV-13). Inputs need validating against the service's own lists (OV-14).
- **Privacy.**
  - Frames, including the Music spectrum derived from the active user's sound, reach any bus client, remote users included (OV-06).
  - The active user's sound output is captured for as long as their session is the active one, even outside Music modes (OV-05).
- **Supply chain.** GitHub Actions are referenced by tag rather than full commit SHA, which GitHub's own hardening guide recommends against. There's no dependency audit (`cargo deny`/`cargo audit`), and the PKGBUILD trusts an auto-generated GitHub archive by checksum only (OV-16).
- **Development workflow.** `scripts/dev/setup.sh` runs under `pkexec` and, from Phase 7, builds the workspace, so every dependency's build script runs as root (P5-03).
- **Repository privacy.** The commit guard works but is client-side only, with no safety net in CI (OV-22).

## Bottlenecks and performance

| Area | Risk | Where |
|---|---|---|
| USB writes and sensor reads on the tick thread | Frames stall up to 5 s on a stuck device; jitter from slow sensor reads; the Music delay target breaks | OV-03, P5-01, P7-06 |
| Audio capture whenever someone is logged in | A continuous capture stream and 384 kB/s through a pipe for the active session, even when no Music mode is shown | OV-05, P9-01 |
| Helper retries in sessions polkit refuses | One attach attempt and one journal line every 2 s per inactive or remote user, for ever | P9-02 |
| Pre-commit guard | Format, lint and the whole test suite on every commit, documentation commits included, and from Phase 10 headless weston too | P5-08 |
| Real-hardware end-to-end runs | Days per full cross (estimate below) | OV-04 |
| Dev recording | About 150 MB a day of frame log, never rotated | OV-21 |

### The real-hardware run, estimated

The real service ticks at 100 ms and can't be sped up: a faster tick is ruled out by rule 9, as the Phase 9 plan notes. So every scenario on the real cooler costs real time. This is an **estimate, unverified**. It assumes about 4.5 s per scenario run (40 ticks plus D-Bus set-up) and counts only what the plans list.

| Plan | What runs on the real cooler | Runs (approx.) | Time (approx.) |
|---|---|---|---|
| Phase 7 (modes 1–6) | 6 cycle-position scenarios × 21 positions × 12 mode variants; 30 switch pairs × 21 positions; about 25 other scenarios per variant; all × 4 rotations | ~9,800 | ~12 h |
| Phase 8 (adds 7–12) | 15 mode/unit variants; 102 new switch pairs × 21; × 4 rotations | ~17,600 | ~22 h |
| Phase 9 (adds 13–23) | 374 new switch pairs × 21 × 4; value-mode scenarios; loop positions | ~36,000 | ~45 h |
| Whole cross after Phase 9 | everything above | ~63,000 | **~3–4 days** |

The plans say "a few hours" (Phase 7) and "hours" (Phases 8 and 11). Phase 8's `--modes` flag helps each commit, but a mode's switch pairs grow with the number of modes already drawable: mode 22's commit alone runs about 3,500 real switch runs, about 4–5 h by the same assumptions. The real device adds evidence that the in-process engine tests can't give (sandbox, D-Bus, polkit, device path, real timing). It adds little for the 20th cycle position of the same scenario, which runs through the same pure code. See [Questions for the owner](#questions-for-the-owner), Q1.

## Coherence across the plans

| # | Inconsistency | Where | Effect |
|---|---|---|---|
| C1 | The PRD table runs Phases 5 and 6 in parallel, and 8, 9 and 10 in parallel. But Phase 6 extends Phase 5's workspace, `odc-testkit`, udev rule, dev scripts and CI; Phase 9 depends on Phase 8 (`draws`, `cycle_match`, `--modes`, the temperature rules); and Phase 10 depends on 8 and 9 (Music setters, `AudioConnected`, every mode drawable for its real-mode test) | PRD Implementation Phases and Parallelism Notes; the plans' Related Plans sections | Parallel worktrees would conflict, or start before their inputs exist (P4-01) |
| C2 | CI starts on Ubuntu with `cargo test --workspace` (Phase 5). Phase 10 adds GTK crates and moves only the UI jobs to an Arch container | Phase 5 Task 10, Phase 10 Task 10 | The Ubuntu job can't build `odc-app` without GTK 4 development files (P4-05, P10-03) |
| C3 | `check()` in the PKGBUILD runs "the hardware-free tests", but Phase 10's layer-3 tests start headless weston from `cargo test` | Phase 11 Task 2, Phase 10 Tasks 3–7 | Users' `makepkg` fails, or silently skips them (P10-04, P11-08) |
| C4 | The PRD's success metric "same timing as DeepCreative — compare frame timestamps against the Wine capture" has no task in any plan for the real service. The monotonic write time needed to measure it only arrives in Phase 9 | PRD Success Metrics; Phase 7 Task 9; Phase 9 Task 3 | The metric can't be signed off in Phase 11 (P7-13) |
| C5 | Phase 11 promises the checklist at 100 % against OpenDeepCool, but some rows describe DeepCreative-only or cooler-only behaviour (P8 blanking after about 10 s, D28, D31, M10) | `parity-checklist.md`; Phase 11 Task 7 | "100 %" needs categories: proven, replaced by an owner decision, or device behaviour that can't be tested unattended (P11-16) |
| C6 | The gpu-rank unit uses `ReadWritePaths=/var/lib/opendeepcool` without the `-` prefix, but only the display service creates that directory (`StateDirectory=`), and it starts after the helper | Phase 6 Task 9, Phase 7 Task 8 | On a fresh install the ranking is likely missing at the first start, so a PC with two GPUs may default to the integrated one (P6-14) |
| C7 | Integrated amdgpu power is hidden only when the GPU is ranked `Integrated`. When ranking failed (C6, or a failed query), an APU's power, which includes the CPU, would be drawn as Gpu power | Phase 6 Task 8, Phase 8 Task 8 | Breaks rule 11 in a failure case; fail safe instead (P8-06) |
| C8 | The design's decision D8 says the theme monitor watches "the parent of `current/`", while its Theme section and the Phase 10 plan say `current/` | `settings-app.md`; Phase 10 Task 7 | One of them misses the folder move (P10-06) |
| C9 | Line-number references in plans have already drifted (Phase 7 switched to section names; Phases 5 and 6 still cite line ranges) | Phases 5, 6 | Agents land on the wrong lines (P4-03) |
| C10 | Small record drift: README "Next, Phase 4"; `display.md` "sensors.md (to come)"; the checklist's sign-off says 73 rows while it now has 82; `frames/README.md` says "never capped" next to the 9999 cap; the PRD footer still says "DRAFT" | the files named | Low; an errata pass before Phase 5 (P2-08, P3-02) |

## Best-practice checklist

| Practice | Status | Note |
|---|---|---|
| Least privilege for the long-running process | ✓ | Unprivileged system user, empty capability set, sandbox |
| No root process trusts data writable by a less privileged account | ✗ | OV-01 |
| systemd hardening | △ | Good set. Add `PrivateNetwork=yes` (the system bus is a file-system socket and stays reachable, systemd.exec), `ProtectProc=invisible` (recommended by systemd.exec for most services), `UMask=0077`, `RestrictSUIDSGID=yes`, `RemoveIPC=yes`, `SystemCallFilter=~@privileged @resources` (P7-09) |
| Liveness: watchdog, readiness, restart backoff | ✗ | OV-03 |
| Bounded start-up of one-shots | ✗ | `Type=oneshot` has no start timeout by default (systemd.service); the service is ordered after two of them (P6-03) |
| D-Bus policy and polkit | △ | Right subject kind and actions; policy caveat and in-method checks (OV-13); validation (OV-14) |
| Data minimisation | △ | Logs never hold samples or readings (good); audio captured even when unused (OV-05); frames broadcast (OV-06) |
| Input validation at trust boundaries | △ | D-Bus arguments, audio samples, theme values (OV-14, P9-03, P10-05) |
| `unsafe` isolated and audited | ✓ | `forbid` in the workspace; one helper; struct layout tests against the kernel headers |
| Deterministic, exact arithmetic for displayed numbers | ✗ | Rounding up floating-point values (OV-08) |
| Supply chain: pinned actions, dependency audit, signed release | ✗ | OV-16 |
| Reproducible packaging per Arch guidelines | △ | Follow the Rust package guidelines (`cargo fetch --locked` in `prepare()`, `--frozen` in `build()` and `check()`) (P11-07) |
| Install and upgrade scriptlets | ✗ | Ordering (OV-02); upgrade restart (OV-18); validated deletions (P11-03) |
| Tests independent of the implementation | ✓ | Python oracle, spec-driven, distinct values per metric |
| Test pyramid with bounded cost | △ | OV-04 |
| Privacy in a public repository | ✓ | Local-only facts, a guard, identity check; CI safety net missing (OV-22) |
| Accessibility | ✓ | Accessible names, contrast ratios computed, focus never applies a tile |

## Findings register

Each overview finding gathers the phase findings behind it. Details and recommendations are in the phase reviews.

| ID | Severity | Category | Finding | Phase findings |
|---|---|---|---|---|
| OV-01 | High | Security | Root programs (detection one-shot, `post_remove`) read and write a record in the state directory that systemd makes owned by `opendeepcool`. That account can replace or symlink it (`fs.protected_symlinks` only protects sticky world-writable directories), so a compromised service can make root clobber files or act on forged data. Put root's records in a root-only directory, write them symlink-safely, and validate them as fixed booleans | P6-01, P11-02 |
| OV-02 | High | Packaging, correctness | `post_install` runs before pacman's post-transaction hooks (sysusers, D-Bus reload, udev reload and trigger), so `enable --now` starts a service whose account, bus policy and device access don't exist yet. With `RestartSec=1` and the default 5 starts in 10 s, it can end failed until reboot, depending on how long the hooks take | P11-01, P11-04, P8-08 |
| OV-03 | High | Availability | An engine-thread panic leaves the unit "active" with a blank cooler; USB writes can block for up to 5 s on the tick thread; sensor snapshots run on it too; the default start limit stops restarts. Recommend `panic = "abort"`, `Type=notify` with `WatchdogSec=` fed by the tick, a device-I/O thread with a latest-frame mailbox, a sensor thread, and `RestartSteps=`/`RestartMaxDelaySec=` (systemd ≥ 254) with `StartLimitIntervalSec=0` | P5-01, P7-01, P7-02, P7-06 |
| OV-04 | Medium–High | Process, bottleneck | Real-hardware runs aren't budgeted; the whole cross is estimated at days by Phase 9 | P4-02, P7-08, P8-02, P9-14, P11-15 |
| OV-05 | Medium | Privacy, efficiency | The active session's sound output is captured continuously, even when no Music mode is shown; every other user's helper retries every 2 s, with a log line, where polkit refuses it | P9-01, P9-02 |
| OV-06 | Medium | Privacy | `Frame` signals, including spectra derived from the active user's sound, are broadcast to every bus client, remote users included; `WatchFrames` is open to all | P10-01, P10-02 |
| OV-07 | Medium | Process, integrity | The oracle generator, the ground truth of every test, is local, unversioned and scheduled to be committed only in Phase 11 | P3-01, P11-19 |
| OV-08 | Medium | Correctness | "Round up" applied to floating-point values: `(1 − 700/1000) × 100` is `30.000000000000004` in IEEE doubles, so `ceil` draws `31`. Use integer arithmetic for jiffies, millidegrees, kB and µW | P3-03, P6-05, P7-19, P8-01 |
| OV-09 | Medium | Coherence | PRD dependencies and parallelism don't match the plans (C1) | P4-01 |
| OV-10 | Medium | Coherence, CI | CI, the guard, UI tests and `check()` run in different environments that the plans don't reconcile (C2, C3) | P4-05, P10-03, P10-04, P11-08 |
| OV-11 | Medium | Robustness | Boot races: the board's sensor driver loads in `lm_sensors.service` with no ordering against the service; GPU drivers may bind late; the registry rebinds only after a failed read, so a source missing at start stays `NoDevice`, which counts as persistent, and its modes stay disabled until a restart. Also C6 and C7 | P6-04, P6-14, P7-10, P8-06 |
| OV-12 | Medium | Safety, scope | `sensors-detect --auto` runs automatically on any PC, at install time (inside `pacman`) and at boot, probes hardware lm-sensors itself warns about, and enables driver loading for every sensor chip. That reaches past "only the cooler" | P6-02, P6-03, P11-04 |
| OV-13 | Medium | Security | The dev interface ships in the product binary; its group restriction relies on the bus policy, which a message without an interface field can slip past unless rules pair interface and destination (dbus-daemon(1)) and the method checks the caller itself | P7-03, P7-04 |
| OV-14 | Medium | Security | D-Bus arguments (`ChooseGpu`, `SetCoolerFanInput`, `SetPumpInput`) are validated as "non-empty" only. Validate them against the service's own lists and never build paths from them | P7-05 |
| OV-15 | Medium | Security, testability | NVML runs inside the long-running service (closed-source code in its address space, NVIDIA device nodes, compatibility with `MemoryDenyWriteExecute=` unverified). CUDA in the sandboxed rank helper may fail, ranking an NVIDIA card `Unknown`, below an Intel iGPU. None of it can be tested on the owner's PC | P6-06, P6-07, P11-13 |
| OV-16 | Low–Medium | Supply chain | Actions pinned by tag; no `cargo deny`/`cargo audit`; the PKGBUILD trusts an auto-generated archive by checksum | P5-06, P5-07, P11-06 |
| OV-17 | Low–Medium | Development security | `pkexec` dev setup builds as root (P5-03). Group membership gives every process of the owner's session the LP360, the USB `authorized` switch and the power counter (P5-04) | P5-03, P5-04 |
| OV-18 | Low–Medium | Packaging | `post_upgrade` isn't specified: the running service must be restarted on the new binary, and running helpers handled; uninstall leaves helpers retrying until logout | P11-05, P11-20 |
| OV-19 | Low | Robustness | Suspend and resume isn't a scenario. The hidraw node may survive resume while the cooler lost power, so no `03 08` would be sent | P5-05 |
| OV-20 | Low | Maintainability | The D-Bus contract has no single committed source and no conformance test | P4-04, P7-17, P10-11 |
| OV-21 | Low | Resources | The dev recording grows without limit (about 150 MB a day) | P7-07 |
| OV-22 | Low | Privacy control | The guard is client-side only (`--no-verify`, `GIT_AUTHOR_*` overrides, a fresh clone without `core.hooksPath`); there's no CI safety net with generic patterns or GitHub secret scanning | P2-01, P2-02, P2-03 |
| OV-23 | Low | Documentation | Record drift (C9, C10) | P2-08, P3-02, P4-03 |
| OV-24 | Low | Testing | Unattended real runs can be disturbed by the owner using the app or audio during a multi-hour run; overrides survive a crashed `odc-e2e` until the service restarts | P7-16, P9-10 |
| OV-25 | Medium | Security process | No plan carries a threat model or "must be refused" tests (a dev-interface call from outside the group, path-like D-Bus strings, non-finite audio, a forged detection record, a hostile manifest); this review's threat model can serve as the reference | P4-08 |

## Questions for the owner

These need a decision at the cross-check, because the recommendation touches an owner rule or decision:

1. **Real-hardware scope (OV-04).** Keep "the whole cross on the real cooler, every time" (days per full run), or tier it: the exhaustive scenario cross in-process, where the same engine code runs in seconds with a fake clock; on the real cooler, the full matrix plus one variant of each scenario per commit; the whole real cross at phase end?
2. **Sensor detection (OV-12).** Keep the automatic `sensors-detect --auto` at install and boot on every PC, or make it an explicit action in the app (with admin authorization) offered when no fan inputs are found?
3. **Audio capture (OV-05).** Capture only while a Music mode is shown (the service tells the helper when it wants sound)?
4. **Frames on the bus (OV-06).** Send frames only to watchers, and only to active or inactive local sessions, not remote ones?
5. **Dev interface (OV-13).** Keep it in the shipped binary (so the final parity run tests the packaged binary), or put it behind a cargo feature built only for the dev copy and the parity run?
6. **NVIDIA ranking (OV-15).** If the CUDA query fails, should an NVIDIA card rank `Unknown` (after an integrated GPU, as now), or should a failed query on NVIDIA's desktop driver count as an error to surface?
7. **Suspend and resume (OV-19).** Send `03 08` again after every resume, noticed through logind's `PrepareForSleep(false)` signal? It's a protocol behaviour, so it's the owner's call. A gap measured with Rust's `Instant` can't detect it: `CLOCK_MONOTONIC` stops during suspend.

## Cross-check outcomes

Recorded with the owner, 2026-10-26 and 2026-10-27. The findings above keep their original text.

| ID | Outcome | Where the change went |
|---|---|---|
| OV-01 | **Accepted, applied.** The detection's record moves to its own root-only directory, `/var/lib/opendeepcool-detect/` (root, 0700). It holds only yes/no facts, and is refused if it's a link or isn't root's alone. `post_remove` reads only those facts. Nothing else in OpenDeepCool reads the record, so nothing else changes | PRD (Service model, System Footprint, Decisions Log); `sensors.md`; Phase 6 plan (Approach, Invariant, Recommendation, Task 10, AC7, Validation); Phase 11 plan (Recommendation, Task 1, Task 3, Task 5, AC2) |
| OV-02 | **Accepted, applied, with a pacman hook,** the owner's choice of the best practice:<br>• units enabled by symlinks the package ships;<br>• a post-transaction hook starts the service after systemd's hooks;<br>• an upgrade hook restarts it;<br>• a pre-transaction hook stops it before removal;<br>• `post_install` keeps only the dev-copy removal and the message<br>• **Superseded (2026-11-10, owner): Arch's guidelines.** The package enables and starts nothing (Arch Wiki, systemd: Arch "does not enable most services on installation"); the user turns it on with the settings app's Start at boot switch or two commands, after every hook has run, so the ordering problem is gone. An upgrade hook restarts a running service with the systemd package's `systemd-hook restart`; `pre_remove` stops and disables. The package never removes the dev copy: the owner runs `odc-dev teardown` first, so P11-03's manifest-driven deletion is gone too (Phase 11 review, "Before Task 1") | PRD (Packaging, System Footprint, Decisions Log, Phase 11 details); Phase 11 plan (Approach, Recommendation, Tasks 1–3 and 5, Risks, AC1) |
| OV-03 | **Accepted, applied:**<br>• one thread per job: a tick without I/O, the device writer, the sensor reader, D-Bus, and the audio reader in Phase 9;<br>• a panic ends the process;<br>• a watchdog fed only while every thread progresses;<br>• `Type=notify`;<br>• restarts back off and never stop | PRD (Architecture Notes, Service model, Technical Risks, Decisions Log); Phase 5 plan; Phase 7 plan (Approach, Recommendation, diagram, Tasks 6, 8–10, AC3, AC8, Risks); Phase 9 plan (re-check timer) |
| OV-04 | **Accepted, applied** (Q1). It was explained first: about 63,000 real-time runs, repeating the in-process tests of the same code. On the real cooler: one example of each mode and of each test type. The whole matrix and every scenario, at every position and rotation, run in-process | AGENTS.md rule 5; PRD (Key Hypothesis, Success Metrics, Testing Strategy layer 4, Phase details, Decisions Log: Testing); Phase 5, 7, 8, 9 and 11 plans |
| OV-05 | **Accepted, applied.** Sound only while a Music mode is shown (`AudioWanted`, Q3: yes). The helper follows events instead of retrying every 2 s, logs only changes of state, and doesn't run for system accounts. Owner, the same day: the PC has one user at a time on its one seat, and only the active user needs access, so nothing handles simultaneous users | PRD (Service model, Settings app ↔ service, Music Mode, User Flow, System Footprint, Decisions Log: Audio capture, Users); `music.md`; `settings.md`; checklist M21; Phase 9 plan (seat0 only) |
| OV-06 | **Decided, except the sound source** (2026-10-27): it waits for the research in Phase 9 Task 0, and until then the source stays the default output's monitor.<br>• **Sound source decided** (owner, 2026-11-05, after Phase 9 Task 0): everything on the default output's monitor, as DeepCreative does on Windows; a music-only capture works, but only Spotify of six players tags its sound as music.<br>• The owner wants to try taking only the sound tagged as music (PipeWire `media.role` Music), with research first, before Phase 9.<br>• Frames: decided later the same day (Q4). No remote or inactive user uses the service, only the current logged-in user: every call is checked, and frames and state go to each authorized watcher alone (P10-01 outcome) | PRD (Open Questions, Music Mode, Settings app ↔ service, Decisions Log: Audio source, Who may use OpenDeepCool); `music.md` (Source, planned); `settings.md`; checklist T7; Phase 7, 9 and 10 plans (Task 0 research in Phase 9) |
| OV-07 | **Accepted through the Phase 3 review** (2026-10-27, P3-01): the generator moves to `tools/oracle/`, committed, in Phase 5 Task 0, with a regeneration check in the guard and CI; Phases 7–9 extend it there, and Phase 11 deletes only the DeepCreative parts left in `research/`. Since the Phase 11 review, that deletion is Phase 12's, after `v1.0.0`.<br>• **Note (2026-10-28, owner):** in Rust, a separate program in `tools/oracle/` that shares no code with OpenDeepCool and rebuilds the committed frames byte for byte; the Python stays local (P3-01's note; AGENTS.md rule 13) | Phase 5 plan (Task 0, Task 10, AC4, Validation); Phase 7, 8, 9 and 11 plans; PRD (Testing Strategy, Phases 5 and 12, Decisions Log: Oracle generator) |
| OV-08 | **Accepted, applied.** Exact whole-number arithmetic for every number drawn, from the sources' integer units. Owner, the same day: every measurement rounds to the nearest whole number, halves up, °F once from the exact °C (checklist D43).<br>• This changed 24 expected °F frames (57 °C → `135°F`, 7 °C → `45°F`). They were regenerated on 2026-10-26 at the owner's request, and the Phase 8 and 9 capture counts recounted (Phase 8: 70 compared instead of 92; Phase 9: still 79).<br>• The design mockups' generator used DeepCreative's rounding; fixed and the mockups regenerated on 2026-10-26 | PRD (Sensor architecture, Decisions Log: Numbers drawn, Rounding); `display.md` (Values, Unavailable values, S7, S19, S20); `sensors.md`; `frames/README.md` and the regenerated frames; checklist D42, D43; Phase 6, 7, 8 and 9 plans |
| OV-09 | **Accepted through the Phase 4 review** (2026-10-27, P4-01): one phase at a time, 5 to 11; 5 to 12 since the Phase 11 review added Phase 12 | PRD (Implementation Phases, Parallelism Notes, Decisions Log: Phase order) |
| OV-10 | **Accepted through the Phase 4 review** (2026-10-27, P4-05): every CI job in the `archlinux:base-devel` container from Phase 5; the weston tests behind their own feature, outside `cargo test --workspace`, the guard and `check()` | Phase 5, 10 and 11 plans; PRD (Testing Strategy, Decisions Log: CI environment) |
| OV-11 | **Decided through the Phase 6 and 8 reviews** (2026-10-27): sources missing at start are looked for again (every 5 s for two minutes, then every 60 s), "no device" counts as lasting only after those two minutes, the service starts after `lm_sensors.service`, and the rank helper's unit declares the state directory itself, so systemd creates it before the helper's first run (P6-04, P6-14, the rest of P7-10); AMD GPU power is shown only on a GPU ranked dedicated (P8-06) | Phase 6, 7 and 11 plans; `sensors.md`; PRD (Sensor registry, Decisions Log: Sources that appear late) |
| OV-12 | **Decided through the Phase 6 review** (2026-10-27, Q2): detection stays automatic, made safer: not when a fan reading exists, 120 s at most, the service doesn't wait for it, and the install docs say so beforehand | Phase 6, 7 and 11 plans; `sensors.md`; PRD (Must row, Service model, Technical Risks, Decisions Log: Sensor detection) |
| OV-13 | **Accepted, applied.** The dev interface stays in the shipped binary (Q5: keep), at its own object path. It's checked three ways: by the D-Bus policy (every rule paired with the destination), inside each call (the caller's groups), and by polkit | PRD (dev footprint, Decisions Log); Phase 7 plan (Recommendation, Tasks 4, 7, 8, AC6, Risks); Phase 9 plan (`OverrideAudio`) |
| OV-14 | **Accepted, applied.** Every D-Bus argument is checked against the service's own lists, with length limits; the settings file is checked for form; no path is built from a caller's string | PRD (Settings app ↔ service, Decisions Log); Phase 7 plan (Recommendation, Tasks 5, 7, AC6) |
| OV-15 | **Decided through the Phase 6 and 11 reviews** (2026-10-27): NVML stays in the service, loaded only on NVIDIA PCs, with a test (P6-06); a failed kind query stays unknown, logged and named in the GPU list (P6-07, Q6); the NVIDIA device access uses `DeviceAllow=`'s `char-<group>` form from systemd.resource-control(5), safe where NVIDIA's driver isn't loaded, and the README and the report say NVIDIA is untested (P11-13).<br>• At this review's cross-check (2026-10-27), NVML inside the service's sandbox, which no plan covered: `SystemCallErrorNumber=EPERM` is always set, so a call outside the system-call filter fails instead of killing the service; a library that can't be loaded or started gives its own message (`LibraryFailed`), no longer reported as missing; Phase 11 and the README say NVML is untested in the sandbox ([Found at the cross-check](#found-at-the-cross-check-2026-10-27)) | Phase 6, 7, 10 and 11 plans; `sensors.md`; `settings.md`; the designer's brief; PRD (Decisions Log: NVML in the service) |
| OV-16 | **Decided through the Phase 5 and 11 reviews** (2026-10-27): actions pinned to full commit hashes with a read-only token, checked at each phase sign-off without Dependabot (P5-06); `cargo deny check` in CI (P5-07); no signed tags, and the PKGBUILD builds the published tag through git, checked by makepkg's checksum of its files, instead of GitHub's generated archive (P11-06, P11-17)<br>• **Superseded in part (2026-11-10, owner):** release tags are signed with one long-lived PGP key the owner holds, checked by the PKGBUILD's `?signed` source and `validpgpkeys` (Arch package guidelines: "Sources should be verified using PGP signatures wherever possible"); the git source and its checksum stay (Phase 11 review, "Before Task 1") | Phase 5 plan (Task 10, Risks); Phase 11 plan (Task 2); AGENTS.md How to work; PRD (Packaging, Decisions Log: CI supply chain, Release source) |
| OV-17 | **Accepted through the Phase 5 review** (2026-10-27): the dev setup builds as the user, and only `install-root.sh` runs with `pkexec` (P5-03); the dev-group membership's consequences are written down and accepted on the development PC (P5-04).<br>• **Note (2026-10-28, owner):** the dev setup is a Rust tool, `odc-dev`, with the same split (P5-03's note) | Phase 5 and 7 plans; PRD (dev footprint, Decisions Log: Dev setup) |
| OV-18 | **Accepted through the Phase 11 review** (2026-10-27): the upgrade hook restarts the service and each logged-in user's audio helper on the new binary, and the remove hook stops them (`systemctl --user --machine=<user>@.host`), checked on the owner's PC; if that fails there, the owner chooses the fallback then (P11-20). The upgrade test starts from the previous published version, and a real upgrade runs on the owner's PC (P11-05)<br>• **Superseded (2026-11-10, owner):** no pacman step reaches into users' sessions. The upgrade hook restarts only the system service; the sound helper exits when its program file is replaced or removed, and its unit's `Restart=on-failure` starts the new one (Phase 11 review, "Before Task 1") | Phase 11 plan (Recommendation, Tasks 2, 3 and 5, Risks); PRD (System Footprint, Decisions Log: Audio helpers on upgrade and removal) |
| OV-19 | **Accepted, applied** (Q7). The owner: when the PC comes back from standby, OpenDeepCool must be back; the monitor turning off or the screen locking changes nothing. After every wake-up (logind's `PrepareForSleep(false)`), a new conversation with `03 08` and new reading intervals | PRD (Service model, Decisions Log: Standby; Testing Strategy: test types); `protocol.md` Standby; `sensors.md`; `display.md` S18; checklist P10, S11; Phase 5, 6, 7, 9 and 11 plans |
| OV-20 | **Accepted through the Phase 4 review** (2026-10-27, P4-04): one contract document, `docs/spec/dbus.md`, from Phase 7, tested against the service and frozen at `v1.0.0` | Phase 7, 9 and 10 plans; PRD (Settings app ↔ service, Decisions Log: D-Bus contract) |
| OV-21 | **Accepted through the Phase 7 review** (2026-10-27, P7-07): the dev copy records the first 100 reports after each start and every report during a test session, buffered and rotated at 64 MB | Phase 7 plan (Approach, Task 7); PRD dev footprint |
| OV-22 | **Accepted through the Phase 2 review** (2026-10-27, P2-01 to P2-03): the guard checks the identity git will record and rejects binary files; a push-time check re-checks every commit and tag; CI checks every commit's identity and the tree for binary files.<br>• **Note (2026-10-28, owner):** the guard is a Rust program, `tools/guard/`, which one-line hook files start (P2-01's note) | Phase 5 plan (Task 10, AC10, Validation, Risks); PRD (Enforcement, Decisions Log: Commit guard) |
| OV-23 | **Accepted and applied** through the Phase 2, 3 and 4 reviews (2026-10-27): P2-08, P3-02 and P4-03 | README; PRD footer; `display.md`; `frames/README.md`; the checklist's sign-off note; the Phase 3 plan and report; the Phase 5 and 6 plans' references |
| OV-24 | **Decided through the Phase 7 and 9 reviews** (2026-10-27): a dev test session refuses other callers' changes as busy, and it ends, with every override, when the test's connection leaves the bus (P7-16); `odc-e2e` repairs a leftover test sink and a stopped audio helper at start (P9-10) | Phase 7 and 9 plans; PRD (dev footprint, Decisions Log: Dev test session) |
| OV-25 | **Accepted through the Phase 4 review** (2026-10-27, P4-08): the missing refusal tests (non-finite samples, malformed dev manifests), and AGENTS.md rule 5 asks for refusal tests at every entry point, with this review's threat model as the reference. Since this review's cross-check, rule 5 points to [Entry points after the cross-check](#entry-points-after-the-cross-check-2026-10-27) instead | AGENTS.md rule 5; `music.md`; Phase 5, 9 and 11 plans |

Questions:
- **Answered:** Q1, Q3 and Q5 (above); Q4 and Q7 later the same day (only the user at the PC; back after standby: OV-06, OV-19).
- **Answered in the Phase 6 review** (2026-10-27): Q2 (detection stays automatic, made safer) and Q6 (a failed NVIDIA query stays unknown, made visible).

## Found at the cross-check (2026-10-27)

Found while checking this review against the outcomes of the eleven phase reviews (owner's request, 2026-10-27):

- **NVML inside the service's sandbox.** The Phase 6 review left NVML's fit with `MemoryDenyWriteExecute=yes` and `SystemCallFilter=@system-service` unverified. P6-06's outcome passed it to Phase 11, but P11-13 settled only NVIDIA's device files. By default a call outside the filter kills the program at once (systemd.exec(5), read 2026-10-27), so on an NVIDIA PC the service could crash at every start. A refused load would also have been reported as a missing library, because one `nvml-wrapper` error covers both (Context7, 2026-10-27).
  - **Outcome:** accepted (owner). `SystemCallErrorNumber=EPERM` is always set. NVML's load and start errors give `LibraryFailed` with the loader's or NVML's own message, and NVIDIA's driver not loaded yet counts as no device, so a late driver is still found. Phase 11 and the README say NVML is untested in the sandbox. See OV-15.
  - Phase 6 plan (Evidence, Task 2 reasons, Task 8); Phase 7 plan (Evidence, Task 6 availability, Task 8 sandbox); Phase 11 plan (Tasks 1 and 4, Risks); `sensors.md`; `settings.md`; PRD (Decisions Log: NVML in the service).
- **A broken GPU ranking file.** The service reads `gpu-rank.json` at every start, but no plan said what happens when the file doesn't parse or holds something unexpected (AGENTS.md rule 5: forged or malformed files).
  - **Outcome:** accepted (owner). It's treated as stale: logged once and deleted, so the helper ranks again at the next start. Until then every GPU's kind is unknown. A test covers it.
  - Phase 6 plan (Task 7).
- **A faked wake-up.** The service takes logind's `PrepareForSleep` only from `org.freedesktop.login1`, but its tests used a fake watcher, so nothing proved the sender check.
  - **Outcome:** accepted (owner). A test on a private `dbus-daemon`: the signal from another connection changes nothing; from the name's owner, it starts a new conversation with the cooler.
  - Phase 7 plan (Task 7, Risks).
- **The threat model AGENTS.md rule 5 points to was from before the cross-check.** The component table above still shows the detection record in the service's directory, an audio helper in every session and no pacman hooks. It names inputs only in general, which is how the two gaps above went unnoticed.
  - **Outcome:** accepted (owner). [Entry points after the cross-check](#entry-points-after-the-cross-check-2026-10-27) lists each entry point as decided, and rule 5 points to it. The text above stays as written.
  - AGENTS.md rule 5.
- **Two PRD open questions the Phase 6 plan already answers:** the signal that tells a dedicated GPU from an integrated one, and how the service reads CPU power. The plan's Task 1 would have recorded them when implemented.
  - **Outcome:** recorded as answered now (owner); Task 1 checks them against what it builds.
  - PRD (Open Questions, Technical Risks, System Footprint); Phase 6 plan (Task 1).
- **Documents behind the decisions.** A last check of every outcome against the PRD, the plans and the spec found the spec and the checklist still saying "Phase 6 decides" about the two answered questions, older Outcome lines overtaken by later rounds, the Phase 3 plan's and report's history notes, and the README's status.
  - **Outcome:** the owner's rule (2026-10-27): the reviews' Outcome lines win over the PRD, the plans and the spec, and a later outcome supersedes an earlier one (AGENTS.md, How to work; [README](README.md)). The spec, checklist row S4, the PRD and Phase 6 Task 1 now record the decisions of 2026-10-24; the older outcomes (P1-03, P2-08, P3-01, P4-01, P4-08, P6-06, P6-12) carry dated notes; the history notes and the README are current.
  - `sensors.md` (GPU choice, CPU power); `parity-checklist.md` (S4); PRD (Sensor architecture); Phase 6 plan (Task 1); Phase 3 plan and report; README; AGENTS.md; this folder's README.

## Entry points after the cross-check (2026-10-27)

What each entry point must refuse, as decided at the cross-check. AGENTS.md rule 5 uses this table for refusal tests. The supply chain and the commit guard are covered by OV-16 and OV-22.

| Entry point | Who can reach it | What it must refuse | Tested in |
|---|---|---|---|
| The service's D-Bus methods | Any local process can send a call | A caller polkit refuses (`use` for reads and watches, `change-settings` for changes; by default only the active local session passes) → `NotAuthorized`. An argument not in the service's own lists, or over its length limit → `InvalidArgument`, and no path is built from it. A ninth watcher of one user, or a 33rd in all → `TooManyWatchers`. Another caller's change during a dev test session → `Busy` | Phase 7 Task 7; Phase 8 (modes 7–12); Phase 10 (`WatchFrames`); Phase 11a Task 10 (`SetUseSystemTheme`, `SetDarkTheme`: two booleans, no argument to refuse but a wrong type, which D-Bus itself rejects); Phase 11a Task 49 (`SetWindowOpacity`, `SetWindowCorners`: a word that isn't one of their three or two, or is over 64 bytes, → `InvalidArgument` and nothing stored; the settings file refuses an unknown word as it does any wrong value); Phase 11a Task 13 (`Readings` and `Levels` reach only a frame watcher that passes the one-second polkit check, nothing otherwise, a watcher that left the bus is dropped, and no `Levels` outside a Music mode or without attached sound or with a value that isn't finite and within 0 to 1) |
| The dev interface (the dev copy, with `--dev` only) | Group `opendeepcool` | A caller outside the group, a raw call without an interface field included: refused by the D-Bus policy, by the caller's groups from `GetConnectionCredentials`, and by polkit | Phase 7 Task 7 |
| logind's `PrepareForSleep` | logind; any process can send a look-alike | The same signal from any other sender: the match rule names `org.freedesktop.login1` | Phase 7 Task 7, on a private `dbus-daemon` |
| `AttachAudio` and the audio pipe | The audio helper of the active local session on seat0, polkit `feed-audio` | An attach outside a Music mode (`AudioNotWanted`) or from a session polkit refuses; a sender that stops passing the one-second re-check; NaN or infinite samples, counted as 0, and samples beyond ±1, clipped | Phase 9 |
| The service's files: `settings.toml`, `gpu-rank.json` | The service and the rank helper, both as `opendeepcool`; root | A settings file that doesn't parse, has a malformed GPU address or a path-like device path, or has a future `version`: moved aside, defaults used. A broken ranking file: logged and deleted, every GPU's kind unknown until it's ranked again | Phase 7 Task 5; Phase 6 Task 7 |
| Readings: sysfs, procfs, NVML | The kernel; NVIDIA's library | Impossible readings → dashes. NVML's load and start errors → their own reason; a system call the filter refuses fails instead of killing the service (`SystemCallErrorNumber=EPERM`) | Phase 6 Tasks 4–8; Phase 7 (`unavailable.txt`) |
| The Start at boot switch's program, `opendeepcool-boot` (root, Phase 11) | Whoever runs `pkexec` with its path, after the administrator's password (polkit `start-at-boot-on` and `start-at-boot-off`, one for each argument, `auth_admin`, active local session only); `pkexec` lets the caller choose the arguments | Not root; no `PKEXEC_UID`, or one that isn't a user ID; no argument, two or more, or one other than exactly `on` or `off` (`--help`, a path, a unit name, other letter cases): exit 2 before anything runs. It never takes a path, unit or option from its caller, and runs `/usr/bin/systemctl` and systemd's two checks with an emptied environment. A failed check or step stops it (exit 1) and names itself | Phase 11 Task 3 |
| The parity run's dev-interface step, `odc-e2e dev-interface-root` (root, Phase 11 Task 9; development PC only) | Whoever runs `pkexec` with its path, after the administrator's password; `pkexec` lets the caller choose the arguments | Not root; no `PKEXEC_UID`, or one that isn't a user ID; any argument; the package not installed; a vendor unit whose `ExecStart=` isn't exactly one line naming the packaged service binary; a unit that isn't active: exit 2 before anything is written. It takes no path or text from its caller: the drop-in's content is fixed, with the binary's path read from the root-owned vendor unit, and it runs `/usr/bin/systemctl` with an emptied environment. It removes what it wrote when its standard input ends, however the run ended | Phase 11 Task 9 |
| Package scripts and pacman hooks (root) | pacman | A malformed dev manifest (an empty line, `/`, a `..` component, a path outside the dev locations): `post_install` removes nothing and says why. Entries are removed one at a time, never recursively. Each user's audio helper is reached only through `loginctl list-users` and `systemctl --user --machine=<user>@.host` | Phase 11 (the container test; the helpers on the owner's PC) |
| The settings app | The user's own session | Theme values outside Omarchy's formats → the default colour; unknown command-line flags (only the tests' five are taken: `--service-address`, `--omarchy-state`, `--frame-log`, and from Phase 11 `--user-bus-address` and `--pkexec`, which choose a bus and the program run as the user in `pkexec`'s place, never anything run as root); in a session the service refuses, only the not-available state. The Start at boot switch (Phase 11): systemd and logind are only read, without a password; a read that fails or doesn't answer within 1 s, or a state outside systemd's manual, reads as unknown, and a unit file state other than enabled or disabled refuses the flip; a flip while one runs, while the state is unknown or while the service is starting is refused. It runs only `pkexec --disable-internal-agent /usr/lib/opendeepcool/opendeepcool-boot on` or `off`, nothing taken from systemd, the bus or the user | Phase 10; Phase 11 Task 3 |
| The audio helper | The user's own session; the service's state; seat0's `ActiveSession` | Nothing it receives gives it access: each attach is the service's polkit decision, and a session change only makes it ask again | Phase 9 |
| Dev scripts (development PC only) | The owner; only `install-root.sh` runs as root, through `pkexec` | `setup.sh` run as root; a manifest with an empty line, `/`, a `..` component, a relative path or a path outside the dev locations (`teardown.sh --check-only`) | Phase 5 |

**Note (2026-10-28, owner):** the dev scripts are now the Rust dev tool `odc-dev`. `setup` refuses root, only its root steps run through `pkexec`, and `teardown --check-only` checks a manifest. The package's dev-copy removal is the same Rust code (`odc-manifest`), run by its hook program. The refusals stay as listed (AGENTS.md rule 13; Phase 5 review, Owner decision before Task 0).

## Phase 11a update (2026-11-18)

What [Phase 11a](../plans/phase-11a-settings-app-ui-review.plan.md) changes in the architecture, from [its review](phase-11a-settings-app-ui-review.review.md). This section only reports: the sections above and the entry-points table stay as decided until each task changes them, with the owner's OK.

- **The root surface shrinks.** The sensor-detection one-shot, its two units, its root-only record and the package's undo of it leave (Task 5). It was the only OpenDeepCool part that ran as root at every boot, and one of the two root programs OV-01 named. The root programs that remain are the package's scripts, the Start at boot switch's program and the development PC's parity step.
- **Fans and pump leave the contract** (Task 4): two methods and seven state keys. The service's saved settings lose two keys, which are dropped at load.
- **Two additions on the frame watchers' path** (Task 13): the `Readings` state key and the `Levels` signal, sent only to a caller that watches frames and passes the one-second check (P10-01's rule). No new method, no new privilege.
- **Two more settings, still no new file** (Task 49, owner, 2026-11-22): OpenDeepCool's own theme's window opacity and corners join the theme choice in the service's settings file, with two setters under `change-settings`; the service stores them and never interprets them.
- **Two new settings, and no new file** (Task 10): the theme choice, "use system theme" and "dark theme", is kept by the service in its settings file for the whole PC, with two setters under `change-settings` (owner, 2026-11-18). The app writes nothing, and uninstalling removes the choice with the rest of the state.
- **Entry points** (the table above) change in the task that changes them: the two setters leave "The service's D-Bus methods" (Task 4); "The detection record" row goes (Task 5); the theme setters joined the same row (Task 10, done), and a test flag, if one is needed for the system's preference, joins "The settings app" row (Task 11); `Readings` and `Levels` join the watchers (Task 13).

## Phase 12 update (2026-12-07)

What each entry point refuses as built at the end of [Phase 12's deep review](../plans/phase-12-deep-review.plan.md), after its Sub-phase 9, for AGENTS.md rule 5. The owner approved this update on 2026-12-04 (Phase 12 plan D14, Q3; architecture review ARC-06), and the [security review](../deep-review/security-review.md) drafted it in its Appendix A. The table above stays as decided; where it and the code differ, this update says what is built.

- **The service's D-Bus methods** (20 on the main interface):
  - polkit is asked before anything else, `AttachAudio()` included (security review SEC-03; the owner confirmed the order on 2026-12-04, plan D14, Q4), so a caller it refuses gets `NotAuthorized` from every method and learns nothing of the state. A check that fails, or that polkit doesn't answer within 5 s, refuses the call the same way, with a warning in the journal; each D-Bus call the service makes itself ends at that limit, so a polkit that stops answering holds up only the calls it was asked about, never the D-Bus side (ARC-03; plan D14, Q1).
  - `Watch()` and `WatchFrames()` count the watchers by Unix user, so they also refuse with `NotAuthorized` a caller polkit allows but whose user the bus doesn't give. A call without a sender is refused the same way, without a journal line; the message bus sets that field on every call it delivers.
  - Then: an argument outside the service's own lists or over 64 bytes → `InvalidArgument`, and no path built from it; a mode whose metrics can't be read → `ModeUnavailable`; a ninth watcher of one user or a 33rd in all → `TooManyWatchers`; another caller's change during a dev test session → `Busy`; `AttachAudio()` outside a Music mode → `AudioNotWanted`, after polkit; a settings file that can't be written → `Failed`. The fan and pump setters and their 1024-byte device paths left with Phase 11a Task 4.
  - The journal: a refused call's line names the call, the caller's unique bus name, its Unix user and the reason. Each user's first refusal is written at once, then at most one line a minute for that user, which counts the refusals left out and ends with the last one's own line; a user counts once however many connections it opens, callers without a user count as one, and past 64 users the rest count together, so neither the lines nor the memory grow with the callers (SEC-08; plan D14, Q5).
  - Tested in `crates/odc-service/tests/dbus/refusals.rs` (every method from a refused caller, in a Music mode and outside one; checks that never answer; one line a minute for twelve connections of one user; a watcher whose user the bus doesn't give), `time_limit.rs` (the 5 s limit, and its refusal counted with the caller's others), the other topic files there, and the limiter's own tests in `crates/odc-service/src/refusals.rs`.
- **The service's D-Bus side keeps running or ends:** the watchdog (`WatchdogSec=15`) is fed only while every watched part progresses, the D-Bus side's check each second included, so a D-Bus side that stops is restarted by systemd (ARC-03; plan D14, Q2). A lost bus ends the service with an error line and exit status 1, and `Restart=on-failure` starts it again; it no longer panics (ARC-05; plan D14, Q2). Tested in `tests/dbus/watchdog.rs`, `tests/runtime.rs`, `tests/dbus/time_limit.rs` and `tests/lost_bus.rs`, all in `crates/odc-service`.
- **The signals the service receives:** `NameOwnerChanged` only from the bus driver, `PrepareForSleep` only from logind's name owner; a look-alike from any other connection changes nothing. Tested in `tests/dbus/watchers.rs`.
- **The dev interface** (with `--dev` only, 7 methods): a caller outside the service's group, by the groups `GetConnectionCredentials` gives, → `NotAuthorized`, then polkit's `change-settings`; a call that needs the test session while nobody holds it → `NotAuthorized`, and while another caller holds it → `Busy`. `OverrideReadings()` also refuses a metric given twice or missing, a name over 64 bytes, a denominator of 0 and an unknown reason. Its refusals count in the same journal lines. The D-Bus policy still refuses a caller outside the group first. Tested in `tests/dbus/dev_interface.rs`.
- **`AttachAudio()` and the pipe:** polkit's `feed-audio` first, then a Music mode; the pipe is the service's own, and the caller gets only its write end; samples that aren't finite count as 0, others are clipped to ±1; 200 ms without samples is silence; the reader takes at most 64 KiB at a time.
- **The service's files:** the settings file is refused when it is a link, not a plain file, over 64 KiB, not UTF-8, unparsable (nesting over 80 included), out of form (a mode outside the table, a rotation over 3, a GPU address not in canonical form, an unknown word) or another `version`: moved aside, the last three kept, and the defaults written; retired keys are dropped and unknown fields kept. The ranking file is refused when it is a link, not a plain file, over 64 KiB or not strictly version 1: logged and deleted, a link removed and never followed. The folder is 0700 whichever unit starts first (SEC-04). The check and the read are two steps (SEC-09).
- **Readings:** impossible readings give dashes, never a wrong number or a stop: a negative value, a counter that goes back, and an energy counter above its own range (SEC-05). Every number from a reading to a digit is computed in 128-bit integers.
- **`opendeepcool-boot`:** unchanged; since Phase 11a its two polkit actions, `start-at-boot-on` and `start-at-boot-off`, are picked by its path and its first argument.
- **`odc-e2e dev-interface-root`** (development PC): unchanged; it runs the checkout's own binary as root, as the development setup does (SEC-11).
- **The package's scripts and hook** (root), in place of the table's row:
  - `post_install` only prints how to turn OpenDeepCool on. `pre_remove` stops the service where systemd runs the root, removes the administrator's files under OpenDeepCool's names in `/etc` and, outside a chroot, `/run` (fixed paths only), and disables every link (`systemctl disable`, `--global`, and `--runtime` outside a chroot).
  - `post_remove`, never in a chroot for the devices: gives the package zones' `energy_uj` back to root, then the cooler's hidraw nodes back to `root:root` 0600, before the account and the group go (Arch Linux review ARL-02; plan D14, Q9). Only a node whose device in `/sys`, or a parent of it, is the LP360 (`3633:000c`, the udev rule's match) and whose group is still `opendeepcool` changes, so an administrator's own rule for the cooler stays. It removes the state directory once the service has stopped, then the account and the group.
  - The upgrade hook runs only systemd's `systemd-hook restart opendeepcool.service`. No script reads the dev manifest, and none reaches into users' sessions (owner, 2026-11-10).
  - Tested by the package test and `crates/odc-service/tests/packaging/scriptlets.rs` (the removal's order, on a fake `/sys` and `/dev` laid out as the kernel lays them out).
- **The settings app:**
  - Flags: `--report` (alone, a user's own) and the tests' six; any other argument is refused. `--report` runs only `pacman -Q opendeepcool`, `systemctl show` with fixed properties, `journalctl` for the three units and `coredumpctl list`, reads `/etc/os-release` and the kernel's release, scrubs the home folder, machine ID, boot ID, host name and login name from what it prints, and sends nothing.
  - An Omarchy theme: its files, `colors.toml`, the theme's `shell.toml` and, only while the window follows the system's theme, the user's own `~/.config/omarchy/shell.toml` (the tests' `--omarchy-config` folder in its place; plan D15, design D78), are each opened read-only without blocking, and refused unread unless the opened file is a plain file of 1 MiB at most; one that grew past it, isn't UTF-8 or gives any other error of the system's is refused too, each with a line that says why, so a FIFO in a file's place can't freeze the window (D79). `colors.toml` must be TOML, or there is no Omarchy theme and the user's file is never opened. Both `shell.toml` files are read line by line, as Omarchy's shell reads them, no longer as TOML (design D71), and the user's is merged over the theme's key by key, the user's keys winning, as Omarchy's shell merges them; its folder is watched only while the window follows the system's theme (D78). A colour is taken in one of Omarchy's forms (`#RGB`, `#RRGGBB`, `#RRGGBBAA`, `rgb(RRGGBB)`, `rgba(RRGGBBAA)`, decimal `rgb(r,g,b)` and `rgba(r,g,b,a)`, `0xAARRGGBB`, a gradient's first colour, or a role of the theme such as `accent`), each parsed into numbers; a decimal channel over 255 reads as 255 and an alpha over 1 as 1 (D71, D72). A colour's own alpha is replaced by its key's alpha in a fill, a background and the picture picker's frames, and multiplied by it in a border (D76). A reference to another key, of either file, is followed at most 16 times, and a 17th or a loop is refused (D72). An alpha is read as Omarchy's readers read it, a quoted one as JavaScript's `Number` reads a text, and one outside 0 to 1 is clamped to it, with a problem line (D77); numbers that aren't finite and widths over 16 px are refused (D58, D66, D67, D70). A missing `[controls]` key takes Omarchy's own fallback, with `[style]` read as `[controls]` (D73). Each refused or missing value takes its fallback and is named in a problem line, a value of the user's file under its own label, never a path, and only numbers reach the style sheet. Tested in `crates/odc-app/src/theme/tests.rs` and `crates/odc-app/src/ui/omarchy.rs`, with a property test that any text in either `shell.toml` reads without a panic and names its problems.
  - Banners escape their text before it is shown as markup. A refusal's words follow logind's view of the session, so the session at the PC is told that the service refused it and that the journal says why (D75). The window leaves GTK's `announce` out where GTK gives it only its test accessibility context, which has no such function and crashed the app (code review CRV-11; tested in `crates/odc-app/tests/announce.rs` and `announce_atspi.rs`). The client's replay of the changes that come while it reconnects (CRV-03) refuses nothing. The Start at boot rules stand.
- **The audio helper:** unchanged; its only flag is `--target <node>`, for the tests; it ends when its program file is replaced or removed.
- **The dev tool, `odc-dev`** (development PC), in place of "Dev scripts": `setup` refuses root, and refuses while the package is installed; only `install-root`, `test-access-root` and `remove-root` run as root, through pkexec, and each needs `PKEXEC_UID`; a manifest with an empty line, `/`, a `..` component, a relative path or a path outside the dev locations is refused. The root steps install the checkout's files as they are (SEC-11; P5-03, OV-17). `teardown` gives the cooler's hidraw nodes back to `root:root` 0600 before it deletes the group, only those of the LP360 still in that group by number (ARL-02; plan D14, Q9; tested in `tools/dev/src/install.rs`).
- **The package's and the dev tool's node reset**, as the security review judged it in Sub-phase 9: each checks a node's group, then changes it by its path, so a node replaced between the two by a replug of another HID device into the same number would be changed too. That can only take access away from that one device until its next udev event, needs a removal as root at that moment, and no user can place a file in `/dev` or `/sys`.
- **The GPU-rank helper** (as `opendeepcool`): sysfs and the GPUs' DRM render nodes; a driver without a kind signal is never opened; an answer over 64 KiB, or an item length the kernel marks as an error, is refused; a failed query leaves the GPU unknown, with its error; its three flags are for the tests, and its unit passes none. Tested in `crates/odc-gpu-rank/tests/`.
- **The commit guard** (development): a listed value in a file's text or name, in a symbolic link's target (CRV-01), in any line of a commit or tag message (comment lines included), in an identity or in a pushed ref's name; a local-only folder; a vendor file type; a file over 2 MiB; a binary file; DeepCreative's code markers outside Markdown; another identity than the no-reply address (SEC-02, SEC-06). A commit that only removes files runs the Rust checks when a change of one of them would (CRV-02), and the checks build the documentation with warnings as errors, private items included (plan D14, Q8). Tested in `tools/guard/tests/hooks.rs`.
- **CI:** no checkout keeps the job's token for the later steps, and every cargo command that resolves the crates fails instead of changing `Cargo.lock` (SEC-12; plan D14, Q7); the sign-off's CI run proves it.

## Phase 13 update (2026-12-16)

What [Phase 13](../plans/phase-13-releases.plan.md) adds to the architecture, as planned, from [its review](phase-13-releases.review.md). This section only reports. The entry points above change in the tasks that build them, with the owner's OK.

- **One trust anchor for releases** (plan D4, D13):
  - One PGP key, the owner's, signs every release tag.
  - The PKGBUILD's `validpgpkeys` names it, and makepkg refuses any other signature and any tree whose archive doesn't match the committed checksum.
  - Its public part is in the repository (`packaging/arch/keys/pgp/`), on the owner's GitHub account and on a keyserver. Its secret part never leaves the owner's PC.
- **A new root entry point on the development PC:** `odc-e2e fresh-install-root --package <file>`, through `pkexec` after the administrator's password (Task 7; review P13-06).
  - It refuses a caller `pkexec` didn't start, any other argument, and a file that isn't an OpenDeepCool package.
  - It removes and installs the package, runs the Start at boot switch's program, and gives the test access back.
- **Two more guard checks:**
  - **Release tags (Task 5):** a pushed `v*` tag must be annotated, signed by the key in its tree, named for the version and on `main`, and carry the changelog's section as its message.
  - **The AUR repository (Task 14):** its pushes pass the same identity and value checks as this repository's, and its files must equal `packaging/arch` on `main`.
- **A new outward-facing surface from `v1.0.0`:** the AUR repository, with its identity set to the project's and its own SSH key (Task 15).
- **The package test reaches the network for releases:** `--published` builds GitHub's copy (and `--aur` the AUR's) in the rootless root, the way users do (Task 6).
- **The D-Bus contract freezes** at `v1.0.0`: a frozen copy of `…OpenDeepCool1` in the tests (Task 13).
- **Layer 2 retires** with DeepCreative's captures after `v1.0.0`, and layer 1's expected frames stay the proof (D11).
- **`CHANGELOG.md`** joins the documents the tests read, and holds every release's notes (D2).

## Sources

Read on 2026-10-26:

- systemd.service(5), freedesktop.org: `TimeoutStartSec=` "disabled by default" for `Type=oneshot`; `RestartSteps=` and `RestartMaxDelaySec=`, added in version 254; `WatchdogSec=`.
- systemd-system.conf(5): `DefaultStartLimitIntervalSec=` 10 s and `DefaultStartLimitBurst=` 5.
- systemd.exec(5):
  - `StateDirectory=` recursively changes ownership to `User=`/`Group=` when the ownership doesn't match;
  - sandboxing options in per-user managers imply `PrivateUsers=` and need unprivileged user namespaces;
  - `PrivateNetwork=` keeps file-system `AF_UNIX` sockets reachable;
  - `ReadWritePaths=` and the `-` prefix for paths that may not exist;
  - `ProtectProc=invisible` is "generally recommended".
- systemd.resource-control(5): `DeviceAllow=` with `char-<group>` names, and "any device groups not resolvable then are not added".
- dbus-daemon(1): "Be careful with send_interface/receive_interface, because the interface field in messages is optional … Always use rules of the form: `<deny send_interface="org.foo.Bar" send_destination="org.foo.Service"/>`".
- Linux kernel documentation, `/proc/sys/fs`: `protected_symlinks` applies to sticky world-writable directories.
- clock_gettime(2): `CLOCK_MONOTONIC` "does not count time that the system is suspended". Rust's `Instant` uses `CLOCK_MONOTONIC` on UNIX (std documentation). org.freedesktop.login1(5): `PrepareForSleep(false)` is sent after a resume.
- Linux kernel source: `drivers/hid/usbhid/hid-core.c`, `usbhid_output_report` calls `usb_interrupt_msg(…, USB_CTRL_SET_TIMEOUT)`; `include/linux/usb.h` defines `USB_CTRL_SET_TIMEOUT` as 5000.
- Arch Linux developer blog, "On scripts and hooks" (2026): a transaction log showing `post_install` running before ":: Running post-transaction hooks…". Also the systemd pacman hooks on an Arch system: `20-systemd-sysusers.hook`, `35-systemd-udev-reload.hook` (which runs `udevadm control --reload`, then `udevadm trigger -c change`) and `dbus-reload.hook`, all `When = PostTransaction`.
- Arch developer manual, Rust package guidelines: `cargo fetch --locked` in `prepare()`, `cargo build --frozen --release` and `cargo test --frozen`.
- GitHub Docs, "Secure use reference": pin actions to a full-length commit SHA; give `GITHUB_TOKEN` read-only contents permission by default.
- IEEE-754 behaviour of the CPU-usage formula, reproduced with Python's `float`.
- For the cross-check, 2026-10-26:
  - Arch Linux dev blog, "On scripts and hooks" (2026-08-09): minimise custom code in install scripts, and enable units by vendor symlinks or presets. Its log shows a post-transaction hook from the package being installed running on its first install.
  - alpm-hooks(5): "Hooks are run in alphabetical order of their file name".
  - D-Bus specification: `GetConnectionCredentials` returns `UnixGroupIDs`, which is either complete or absent; a signal with a `DESTINATION` field goes to that recipient only.
  - org.freedesktop.login1(5): a seat announces changes of `ActiveSession`.
  - PipeWire `keys.h`: `media.role` (Movie, Music, Camera, Screen, Communication, Game, Notification, …).
