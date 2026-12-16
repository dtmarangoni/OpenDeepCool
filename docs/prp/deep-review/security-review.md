# Phase 12, Sub-phase 3: the software security review

**Specialist:** Subagent 2, application security, secure coding and vulnerability assessment
**Reviewed:** 2026-11-25, on branch `phase-12-deep-review`, from `cb18d0b` (Sub-phase 2 closed) to `99ab7eb`
**Prefix of the findings:** SEC
**Inputs:** the [guideline](../final-deep-review-guideline.md), the [plan](../plans/phase-12-deep-review.plan.md), its [solution review](../solution-reviews/phase-12-deep-review.review.md), the [tracking file](deep_review_tracking.md), the [architecture review](architecture-review.md) and its commits, `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Technical Approach, System Footprint, Decisions Log), [`project-overview.review.md`](../solution-reviews/project-overview.review.md) (its threat model and "Entry points after the cross-check"), the spec (`docs/spec/`), and the code of every crate, unit, rule, policy and script that a caller or a file can reach.

## 1. Executive summary

OpenDeepCool's security design is strong, and it is built as designed. The display service runs as an unprivileged account in a tight systemd sandbox; `systemd-analyze security` scores both system units 0.4 and the user unit 0.6, all "SAFE", and each setting left open is one the job needs. Every D-Bus call is checked with polkit by the caller's bus name, for the active local session only; nothing is broadcast; arguments are compared with the service's own lists; the one root program takes only `on` or `off`; the only `unsafe` code is small, documented and sound; files are written atomically with a 0077 umask.

I found no Critical or High issue. I found two Medium ones and thirteen Low ones (SEC-01 to SEC-15):

- **Fixed, each code fix proven by a test or a check that failed before it:**
  - since cargo-deny 0.19 and 0.22, the dependency audit no longer reported unsound and unmaintained crates deeper in the graph, contrary to `deny.toml`'s own rule; that is also why its three ignores "matched nothing" (SEC-01, Medium);
  - the commit guard skipped every message line starting with `#`, which git keeps for `-m` and `-F` messages, so a private value on such a line was committed and pushed (SEC-02, Medium);
  - `AttachAudio()` told a caller polkit refuses which mode the display shows (SEC-03);
  - the GPU-rank helper's unit opened the shared state directory to 0755 each time it ran (SEC-04);
  - an energy counter above its own range at a wrap made the service abort (SEC-05);
  - the guard checked neither file names nor pushed branch and tag names (SEC-06);
  - the Phase 11a report named this PC's GPU driver (SEC-07, the lead).
- **Leads from Sub-phase 2, judged:** no caller who may not use OpenDeepCool can stall the D-Bus side: zbus runs each call in a task of its own, and a new test proves a caller whose polkit checks never answer holds up nobody else (SEC-14, evidence for Q1); the service's core dumps are readable by root alone, so the sound window they may hold exposes nothing beyond root (SEC-15, evidence for Q2); the entry-points table's "Phase 12 update" is drafted in [Appendix A](#appendix-a-entry-points-phase-12-update-draft-for-q3) (ARC-06, Q3).
- **Recommendations and questions:** the refusal journal lines can be used to flood the service's journal (SEC-08); two file reads check a path, then open it (SEC-09); failing watchers keep their slots (SEC-10); the dev tools' root steps trust the owner's checkout, as accepted (SEC-11); CI's checkout keeps its token and builds without `--locked` (SEC-12); the PKGBUILD's signature check waits for Phase 13 (SEC-13).

Eight commits, each through the guard, and this report's. Every password-free check passes; the workspace has 760 tests now, against 753 after Sub-phase 2. The real-cooler checks that the AttachAudio change needs are deferred to Sub-phase 10.

## 2. Review scope

- **Threat model and privilege boundaries:** the overview review's model (assets, actors, entry points) against what is built: who may do what through polkit, the service's account, every step that runs as root.
- **Sandboxes:** each unit in `packaging/systemd/` and `packaging/systemd-user/` against systemd.exec(5) and systemd.resource-control(5), measured with `systemd-analyze security --offline=true`.
- **D-Bus and polkit:** the bus policy, the polkit actions, each method's caller check and argument check, the dev interface's gate, the signals.
- **Code that runs as root:** `opendeepcool-boot`, `odc-e2e dev-interface-root`, the install script and the pacman hook, the udev rules' commands; and the GPU helper's `unsafe` FFI.
- **Input handling:** the settings file, the GPU ranking file, sysfs and procfs readings, the sound pipe, D-Bus arguments, and every panic an input can reach (`panic = "abort"`, overflow checks on).
- **Files and permissions:** the state directory, file modes, umask, links, atomic writes.
- **Privacy:** the journal, `opendeepcool --report`, the D-Bus state, sound capture, and rule 10 in the repository.
- **Supply chain:** `cargo deny`, `deny.toml`, `Cargo.lock`, CI's pinned actions, the PKGBUILD's source check.
- **The commit guard:** whether it catches what rules 6 and 10 promise.

Out of scope, and left to the specialists after me: idiom and lints (Sub-phase 4), Arch packaging practice beyond its security (5), code structure (6), the app's look (7). The settings app's UI was read only for what it runs and renders from outside data.

## 3. Current implementation assessment

### The threat model against what is built

The overview review's model (2026-10-26) still fits: the assets are root's files, the cooler (only the documented messages), the active user's sound, the shared settings and the owner's privacy; the actors are local users in active, inactive and remote sessions, any process of the active session, a compromised service, the supply chain and an AUR user's PC. Since then the attack surface shrank:

- the sensor-detection one-shot, which ran as root at every boot, left in Phase 11a, with its record and the package's undo of it;
- sound is taken only in a Music mode, and only from the active session's helper;
- the package enables and starts nothing, and its scripts reach into no user's session;
- frames, levels and state go to each authorized watcher alone.

Two entry points were added after the model: the settings app's `--report` and the commit guard as a privacy control. Appendix A lists every entry point as built.

### Privilege boundaries

| Who | May | Checked by |
|---|---|---|
| A process of the active local session | read, watch, change, attach sound | polkit `use`, `change-settings`, `feed-audio`: `allow_active` yes, `allow_inactive` and `allow_any` no, each owned by `unix-user:opendeepcool` so the service may ask (polkit(8)) |
| The same, with an administrator's password | turn OpenDeepCool on or off | pkexec, actions `start-at-boot-on` and `start-at-boot-off`, picked by the program's path and its first argument (pkexec(1)), `auth_admin` |
| Any other local process | nothing | polkit refuses it, and with this review it learns nothing of the state (SEC-03) |
| Group `opendeepcool` (the service, and the owner's account on the development PC) | the cooler's hidraw node (rw), the RAPL package counters (r); with `--dev`, the dev interface | udev rule; bus policy, `UnixGroupIDs` and polkit for the dev interface |
| root | the package's scripts and hook, `opendeepcool-boot`, the development PC's root steps | pacman, pkexec |

The service's account owns its state directory and nothing else; it has no capabilities, no new privileges and a read-only system. The root programs are small and take nothing from their caller but one word (`on`, `off`) or nothing.

### The sandboxes

`systemd-analyze security --offline=true` (systemd 262), each unit file as committed:

| Unit | Exposure | What stays open, and why |
|---|---|---|
| `opendeepcool.service` | 0.4 SAFE | `PrivateDevices=` (it needs `/dev/hidraw*`; `DevicePolicy=closed` with `DeviceAllow=char-hidraw rw` and NVIDIA's two groups instead), `RestrictAddressFamilies=AF_UNIX` (D-Bus, `sd_notify`), `ProcSubset=` (it reads `/proc/stat` and `/proc/meminfo`), `DeviceAllow=char-rtc r` (implied by `ProtectClock=yes`, systemd.exec(5)), no `RootDirectory=` |
| `opendeepcool-gpu-rank.service` | 0.4 SAFE | the same, with the DRM render nodes and NVIDIA's three groups; `ProcSubset=` because NVIDIA's driver keeps files in `/proc/driver/` |
| `opendeepcool-audio.service` (user) | 0.6 SAFE | `@resources` and realtime (PipeWire's client), `ProtectHome=read-only` (the user's PipeWire configuration), `AF_UNIX` (the buses, PipeWire); a user manager can't filter IP addresses, so `PrivateNetwork=yes` closes the network |

Every setting the scorer marks open has a reason in the unit's own comments, and a test pins each protection (`crates/odc-service/tests/packaging/unit.rs`, `crates/odc-gpu-rank/tests/unit_file.rs`, `crates/odc-audio/tests/unit.rs`). `DeviceAllow=char-hidraw` opens every hidraw node to the device policy, but file permissions still close all but the cooler's: a fixed node path couldn't follow the cooler to a new number after a reconnect. One mode was missing: the GPU-rank unit's state directory (SEC-04, fixed).

### D-Bus and polkit

- **The bus policy** (`packaging/dbus/…OpenDeepCool1.conf`) lets only `opendeepcool` own the name, denies every method call to it unless a rule names the main interface or `Introspectable` at the main path, and lets group `opendeepcool` reach the dev path. Each rule pairs the destination with an interface or a path, as dbus-daemon(1) asks because "the interface field in messages is optional"; zbus itself refuses a call without one ("Missing interface", zbus 6.2's `object_server/mod.rs`), and the dev interface's test proves such a call fails. The system bus here is dbus-broker, which reads the same configuration (dbus-broker-launch(1): "supporting the same configuration syntax").
- **polkit** is asked with the `system-bus-name` subject, the race-free one, and flags 0, so polkit never waits for an authentication agent (`polkit.rs:118`). Every method asks before anything else: `changer()`, `reader()` and `check()` in `dbus.rs`, and, with this review, `AttachAudio()` too (SEC-03). A refused call writes one journal line (SEC-08).
- **Arguments** are compared with the service's own lists: a mode from the table, a rotation 0–3, known words, a listed PCI address, strings at most 64 bytes, no path built from a string. A test now calls all 20 methods from a refused caller (`tests/dbus/refusals.rs`).
- **The dev interface** exists only with `--dev`, at its own path, behind the bus policy, the caller's `UnixGroupIDs` from `GetConnectionCredentials` (a missing list is no) and polkit. Its group is the service's effective group, read from `/proc/self/status`; under `PrivateUsers=yes` the account and group map to themselves.
- **Signals:** `StateChanged`, `Frame` and `Levels` are addressed to each watcher that passed its check in the last second, so the bus delivers them to that connection alone (D-Bus Specification, message routing). The signals the service receives are taken only from their real senders: `NameOwnerChanged` from the bus driver, `PrepareForSleep` from logind's name owner; both are tested with look-alikes.
- **Availability** (ARC-03): zbus 6.2 runs each method call in a spawned task (`object_server/mod.rs:499–524`; `spawn` defaults to true, `zbus_macros` `iface.rs:337`), and the replies to the service's own calls are dispatched by serial outside the message queues (`socket_reader.rs`), so one caller's waiting check holds up no other (SEC-14). What remains is a polkit that stops answering everyone, which is Q1.

### Code that runs as root

- **`opendeepcool-boot`** refuses before anything runs unless it is root, `PKEXEC_UID` is digits, and there is exactly one argument, `on` or `off`; it runs `/usr/bin/systemctl` and systemd's two checks by full path, with an emptied environment, no input and `/` as its folder (`crates/odc-boot/src/lib.rs`). pkexec itself sets a minimal environment and `PKEXEC_UID` (pkexec(1)). `systemctl --global` works on `/etc/systemd/user`, so no user's own unit file reaches it. Nothing to fix.
- **`odc-e2e dev-interface-root`** (development PC only) refuses an argument, a missing `PKEXEC_UID`, a vendor unit whose `ExecStart=` isn't exactly the packaged binary, or an inactive unit; it writes a fixed drop-in into root-owned `/run`, and at the end it unlinks the dev recordings in the service's folder, which can't follow a link (unlink(2) removes the name itself). It runs the checkout's own `odc-e2e` as root (SEC-11).
- **The install script and the hook** (`packaging/arch/opendeepcool.install`, `hooks/opendeepcool-restart.hook`): every expansion is quoted; every path is fixed; `rm -rf` names exact paths in root-owned `/etc` and `/run` (`_odc_overrides`, line 37), and `/var/lib/opendeepcool` only after the service stopped (line 98), with GNU `rm`, which doesn't follow links inside the tree; the RAPL counters are reset by glob over sysfs, which no user can write (line 87). The hook runs only systemd's own `systemd-hook restart`. namcap and shellcheck run in the package's checks. Nothing to fix.
- **udev rules:** the hidraw rule gives group `opendeepcool` the cooler's node only (`3633:000c`), and the powercap rule gives it read of the package zones' `energy_uj` only, never a sub-zone or an MMIO zone, as documented; `RUN+=` names `/usr/bin/chgrp` and `/usr/bin/chmod` by full path with the kernel's own `%p` (udev(7)). The reconnect rule is dev-only.
- **The GPU helper's `unsafe`** (`crates/odc-gpu-rank/src/ffi.rs`): each ioctl's request number is built from the generated structure it carries, so a call can't pass another type; every address handed to the kernel is a live local exposed with `expose_provenance`, the documented way for APIs that carry pointers as integers (std::ptr, Exposed Provenance); answer buffers are capped at 64 KiB and sized from the kernel's own first answer; a negative i915 item length is the kernel's error; CUDA's prototypes follow its documentation and its library is loaded only for a GPU on NVIDIA's driver. I found no unsoundness (the Rustonomicon's FFI rules). The helper runs as the service's account, not root.

### Input handling

- **The settings file** is refused when it's a link, not a plain file, over 64 KiB, not UTF-8, unparsable, out of form or another version; it is moved aside (three kept) and the defaults written, with a temporary file created `O_EXCL`, synced, renamed and the folder synced. The TOML parser limits nesting to 80 (`toml` 1.1.8, `de/parser/mod.rs`), so no stack overflow within 64 KiB. The check and the read are two steps (SEC-09).
- **The GPU ranking** is read strictly (version 1, known keys and kinds, no address twice; JSON nesting at most 16) and deleted when broken; a link is removed, never followed.
- **Readings:** every number from a reading to a digit is computed in `i128` from `i64`/`u64` units, so it can't overflow; counters that go back start a new interval. One wrap computation could overflow (SEC-05, fixed).
- **The sound pipe:** the service makes the pipe and hands the caller only its write end; samples that aren't finite count as 0, others are clipped to ±1; the reader takes at most 64 KiB at a time and checks every 20 ms whether to stop.
- **Panics an outsider can reach:** I traced the D-Bus arguments, both state files, the sound and the readings to their arithmetic and indexing. Only SEC-05 could abort the service, through an impossible reading; a lost bus is ARC-05.

### Files and permissions

The service's state directory is `opendeepcool`'s, 0700; both units use `UMask=0077`, so the files are 0600. The settings, the ranking and the dev recording are written atomically (a new file, synced, renamed). The GPU helper's run used to set the directory to systemd's default 0755 (SEC-04, fixed).

### Privacy

- **The journal** names a refused call by the caller's bus name, and an attach by the caller's Unix user ID and PID, never a user name, and never any sound (`dbus.md`, Sound). The sensor bindings name sysfs paths, which describe the hardware, not the person.
- **`opendeepcool --report`** runs only fixed programs with fixed arguments, reads `/etc/os-release` and the kernel's release, asks `journalctl` with `--no-hostname`, and scrubs the home folder, the machine ID, the boot ID, the host name and the login name from everything it prints (`crates/odc-app/src/report.rs:146`); it lists core dumps and asks the user not to attach one. A panic message names a dependency's source path under the builder's home, which the scrub replaces when the builder is the same user.
- **The D-Bus state** names the GPUs (PCI address, driver, IDs) and the readings, to the active session only.
- **Sound** is captured only while a Music mode is shown: `AttachAudio()` refuses outside one, under the settings lock, and leaving the Music modes closes the pipe at once.
- **Rule 10 in the repository:** no tracked path, ref or commit message holds a value of the local list (checked locally against `docs/local/`); one report named this PC's GPU driver (SEC-07, fixed).

### Supply chain

- `cargo deny check` (cargo-deny 0.22.1, the version Arch ships, and the one installed for this phase) passes; its unmaintained and unsound checks had stopped covering transitive crates (SEC-01, fixed).
- `Cargo.lock` is committed; the PKGBUILD fetches with `--locked` and builds with `--frozen`, as Arch's Rust package guidelines ask; CI doesn't use `--locked` (SEC-12).
- CI's two actions are pinned to full commit hashes that match their tags and are their latest releases (GitHub's API, read 2026-11-25: `actions/checkout` v7.0.1 is `3d3c42e…`, `jdx/mise-action` v5.3.0 is `924e7c5…`); the token is read-only.
  - **(sign-off, 2026-12-16)** `jdx/mise-action` now pins v5.6.2, `409a785…`, its newest release; `actions/checkout` v7.0.1 is still its newest. Each hash is the one its tag names in the action's own repository (section 8, item 16).
- The PKGBUILD builds the release tag through git with `?signed`, and waits for Phase 13 to name the key and the checksum (SEC-13).

### The commit guard

It checks the identity git will record, each staged file's location, type, size, binary-ness, DeepCreative markers and text, each message, and at push every commit and tag again; CI checks every identity and the tree for binaries. Two gaps let rule 10's values through: message lines starting with `#` (SEC-02) and names (SEC-06), both fixed. What it can't know stays out of reach: a value not on the list (rule 10 is wider than the list), a capture saved as plain text outside `research/`, or a value spelled differently.

## 4. Identified issues and weaknesses

1. The dependency audit no longer covered unsound and unmaintained transitive crates (SEC-01).
2. The guard skipped `#` lines of messages, which git keeps (SEC-02).
3. A refused caller learned the mode from `AttachAudio()` (SEC-03).
4. The GPU helper's runs opened the state directory to 0755 (SEC-04).
5. An impossible energy reading aborted the service (SEC-05).
6. The guard didn't check file names or pushed ref names (SEC-06).
7. A report named this PC's GPU driver (SEC-07).
8. Smaller points: refusal lines can flood the service's journal (SEC-08); check-then-open file reads (SEC-09); failing watchers keep their slots (SEC-10); the development PC's root steps trust the checkout (SEC-11); CI's token and lock file (SEC-12); the release key waits for Phase 13 (SEC-13).
9. The leads ARC-03 and ARC-05, judged (SEC-14, SEC-15), and ARC-06's table update (Appendix A).

## 5. Findings by severity

### Critical

None.

### High

None.

### Medium

#### SEC-01: The dependency audit had stopped reporting unsound and unmaintained crates deeper in the graph

- **Evidence:** `deny.toml:10` said "Every vulnerability, unsound and notice advisory is an error", but set neither scope. cargo-deny's changelog: 0.19.0 (2026-01-08) added `advisories.unsound`, "Defaults to `workspace` crates, ignoring `unsound` advisories for transitive dependencies"; 0.22.0 (2026-11-19) changed `advisories.unmaintained` "to default to `workspace` scope instead of `all`". The cargo-deny book: `workspace` (default) means an advisory fails "only … if they apply to a crate which is a direct dependency of one or more workspace crates". Arch ships 0.22.1 (built 2026-11-24), which CI installs. The three ignored advisories (RUSTSEC-2026-0370, -0371, -0372: `zvariant`, `zbus_names`, `zvariant_derive` unmaintained, under atspi's zbus 5) are transitive, so cargo-deny no longer looked at them: hence the baseline's three `advisory-not-detected` warnings. Without the three ignores, the old configuration passed (`advisories ok`).
- **Effect:** an unsound crate (memory-safety advisory) anywhere below a direct dependency, zbus's or gtk-rs's trees for example, would have passed the audit silently since cargo-deny 0.19, and an unmaintained one since 0.22; the one supply-chain gate the project relies on (PRD Decisions Log, CI supply chain) was weaker than its configuration said. None exists today: with every crate in scope, the audit passes with the three ignores.
- **Recommendation:** state both scopes explicitly, as the policy says. Not removing the ignores, which the lead suggested: they still apply, and removing them would hide the three crates rather than record why they're accepted.
- **Done:** fixed in `ddabef9` (`unmaintained = "all"`, `unsound = "all"`). `cargo deny check` passes with no warning; without the ignores it now fails on the three crates, as it did before 0.22. CWE-1395, CWE-1104.

#### SEC-02: The commit guard skipped message lines that start with `#`, which git keeps

- **Evidence:** `check_message` dropped every line starting with `#` (`tools/guard/src/checks.rs:116–119` at `cb18d0b`), and the push check used it for recorded commit and tag messages too. git-commit(1), `--cleanup`: the default is `strip` only "if the message is to be edited. Otherwise whitespace", and `whitespace` is "Same as strip except #commentary is not removed". So `git commit -m "fix" -m "# <value>"` and `git commit -F` keep the line. In a throwaway repository, the old guard let such a commit through at commit and at push, and the remote got the line; the new guard refuses the push.
- **Effect:** a value of the local privacy list (a name, a path, a serial) on a `#` line of a message would reach the public repository, where the owner decided pushed history stays (2026-10-27). Agents commit with `-m` and `-F -` all the time, so the pattern is plausible. Rule 10 names commit messages explicitly.
- **Recommendation:** check recorded messages whole, and in the `commit-msg` hook every line up to git's scissors line, below which an edited message keeps nothing (its verbose diff included).
- **Done:** fixed in `adb9ce4`: `check_message` (the hook) reads up to the scissors line, whatever the comment character, and `check_recorded` (commits and tags at push) reads all of it. A hook test commits and pushes such a line and is refused both times; it failed on the old guard. CWE-693.

### Low

#### SEC-03: `AttachAudio()` told a caller polkit refuses which mode the display shows

- **Evidence:** `attach_audio` checked "a Music mode is shown" before asking polkit (`crates/odc-service/src/dbus.rs:816–823` at `cb18d0b`), so outside the Music modes a refused caller got `AudioNotWanted("mode 1 is shown; sound is taken only in the Music modes …")`. `docs/spec/dbus.md`, Who may call: "Every call is checked with polkit … No remote or inactive session reads or changes anything" (owner, 2026-10-26). The new test failed on it: "refused-load: AttachAudio: Err(AudioNotWanted("mode 1 is shown; …"))".
- **Effect:** any local account, a remote session included, could read the display's current mode and whether it is a Music mode, which says whether the active user's sound is being captured. Small, but against the owner's rule, and a check "missed" once is the one an attacker needs (OWASP, Authorization: "Validate the Permissions on Every Request").
- **Recommendation:** polkit first, as every other method does.
- **Done:** fixed in `6b49644`. A refusal test calls all 20 methods of the contract from a refused caller, in a Music mode and outside one, and requires `NotAuthorized` from each, one polkit question each, nothing stored and nothing registered (`crates/odc-service/tests/dbus/refusals.rs`). `dbus.md` now says polkit is asked before anything else. The Phase 9 test comment attributed "refused before polkit is asked" to the owner's 2026-10-26 decision, which was "sound only in Music modes" (OV-05); the order came from the Phase 9 plan's steps, so I changed it, and ask the owner to confirm (Q4). An allowed helper that attaches outside the Music modes now costs one polkit question more; the helper attaches only when the service says it wants sound. CWE-209, CWE-203.
- **Done (Sub-phase 9, 2026-12-07):** the owner confirmed the order (plan D14, Q4: "all as recommended", 2026-12-04). No living text still credits the owner with the reverse order: none in `crates/`, `docs/spec/`, the README or the PRD (searched again on 2026-12-07); `attach_audio`'s comment and `dbus.md`'s Who may call say polkit comes first. No commit was needed.

#### SEC-04: The GPU-rank helper's runs opened the shared state directory to 0755

- **Evidence:** `packaging/systemd/opendeepcool-gpu-rank.service` declared `StateDirectory=opendeepcool` with no mode; the display service's unit has `StateDirectoryMode=0700`. systemd.exec(5): the directories' "access mode [is] adjusted to the what is specified in … StateDirectoryMode=", which "Defaults to 0755". On this PC, `systemctl show opendeepcool-gpu-rank.service` gives `StateDirectoryMode=0755` and the service 0700. FILES.md and the README document the folder as 0700.
- **Effect:** each run of the helper, on a first start and after the GPUs changed, set `/var/lib/opendeepcool` to 0755 until the service started again, and kept it so if the service then failed: every account could list it. The files stay 0600, so no content leaked.
- **Done:** fixed in `a5b4e3f`: the unit names 0700, and a test requires both units to agree; it failed on the old unit. CWE-276.

#### SEC-05: An energy counter above its own range at a wrap made the service abort

- **Evidence:** CPU Power counted a lower counter as a wrap, `u128::from(zone.max) - u128::from(*before) + u128::from(*after)` (`crates/odc-sensors/src/powercap.rs:115` at `cb18d0b`); with `before > max` that subtraction overflows, and the release profile has `overflow-checks = true` and `panic = "abort"` (`Cargo.toml`). The new test panicked with "attempt to subtract with overflow". The kernel documents `max_energy_range_uj` as the "Range of the above energy counter", so such a value is impossible; the entry-points table says impossible readings become dashes.
- **Effect:** an out-of-range counter, from a buggy driver or firmware, would have stopped the display service at that reading, and again after each restart while it lasted: a denial of service through an input that must only give dashes.
- **Done:** fixed in `6c72ab2`: such a counter starts a new interval, with dashes for that second, as hwmon's counters do when they go back; the sensors spec says so. `--only sensors` passed. CWE-191.

#### SEC-06: The guard checked neither file names nor pushed branch and tag names

- **Evidence:** `check_file` looked for the listed values only in a file's text (`checks.rs:155` at `cb18d0b`), and the pre-push check read the remote ref's name into `_remote_ref` and ignored it (`main.rs:191`). A file or a branch named with a listed value passed both hooks; the new test shows it.
- **Effect:** a name holding a private value would be published by the repository or by GitHub's branch list.
- **Done:** fixed in `48ece20`: a file's name is checked first, at commit and at push, and so is the name each pushed ref gets on the remote (a deletion publishes nothing new). No tracked path, ref or message holds a listed value today, so nothing old is blocked. CWE-693.

#### SEC-07: The Phase 11a report named this PC's GPU driver

- **Evidence:** the lead: `docs/prp/reports/phase-11a-settings-app-ui-review.report.md`, Task 4's row (line 16, a list of the capabilities that ran real) and the parity run (line 183, the whole `--require` list); the same paragraph also listed the GPU drivers that ran through fakes, which names the remaining one. AGENTS.md rule 10, "Drivers tied to the owner's PC". I searched every committed document for the same kind of slip (capability lists, "real" or "this PC" next to a driver, lists of fake drivers); these three passages were the only ones.
- **Done:** fixed in `99ab7eb`: they say "this PC's whole `--require` list, see `docs/local/`" and name devices by role. The pushed history keeps the old text, as the owner decided on 2026-10-27.

#### SEC-08: Each refused call writes a journal line, which a refused account can use to flood the service's journal

- **Evidence:** `Shared::refused` writes a Notice line for every refusal (`dbus.rs:151–158`), before or after polkit; journald drops a service's messages beyond 10,000 in 30 s (journald.conf(5), `RateLimitBurst=`), per service.
- **Effect:** any local account can make the service log at that rate: the service's own lines in the same 30 s are then dropped, and over hours the system journal rotates older entries out sooner (its size limit). The bus itself logs policy denials, so this isn't the only way to flood a journal; the lines carry no attacker-chosen text (the call's name and a number, the bus name), so there is no log injection. OWASP's Logging Cheat Sheet: "Ensure logging cannot be used to deplete system resources … leading to denial of service".
- **Recommendation:** log the first refusal of each caller, then at most one line a minute per caller with a count. It changes what the journal records, so it is a question (Q5).
- **Done (Sub-phase 9, 2026-12-07):** fixed in `f5d5f84`, as the owner answered (plan D14, Q5: "all as recommended", 2026-12-04).
  - **The limit:** `Refusals` (`crates/odc-service/src/refusals.rs`), called from `Shared::refusal`, where the architecture follow-up put every refused call's line, the one at polkit's 5 s limit included. A caller's first refusal is written at once; the rest of its minute are counted, and one line when the minute ends gives the count, the most severe level among them and the last refusal's own line, so the journal still says why (the UI/UX follow-up's D75 words rely on it). A caller with nothing left out in the minute after its last line is forgotten. The lines that count are written from the D-Bus side's check each second; the time is an injected clock, the system's in the service and a fake one in the tests.
  - **A caller is its Unix user**, from the bus's `GetConnectionCredentials`, not its connection: a refused account that opens a new connection for each call gets one line a minute, not one each time. Callers whose user the bus doesn't give count as one. At most 64 users are kept apart; any further one counts with the others in one shared entry, so the memory stays bounded however many users a caller can appear as (a user namespace with subordinate IDs maps one account to many user IDs: user_namespaces(7), subuid(5)). Each refused call's line now also names the user.
  - **journald, checked again:** `RateLimitIntervalSec=` and `RateLimitBurst=` still default to 10,000 messages in 30 s, "applied per-service", with the burst scaled by the free disk space (journald.conf(5), systemd 262); a unit can set its own (`LogRateLimitIntervalSec=`, `LogRateLimitBurst=`, systemd.exec(5)), and OpenDeepCool's units set none. So one account's refusals could use up the whole service's share; now each account adds at most one line a minute.
  - **Tests,** shown to fail first: twelve connections of one user refused, which wrote twelve lines on the old service ("left: 12, right: 1"), now one, then one count a minute later; refusals of every kind count against one line, a refusal at polkit's limit raises the count line to a warning, the SEC-14 test counts its lines that way, and the limiter's own six tests cover the minute, the forgetting, the shared entry past 64 users and a clock that goes back. No test waits a minute: the fake clock moves. `docs/spec/dbus.md` (Who may call) says how refused calls are written. CWE-779, CWE-400.

#### SEC-09: The settings and ranking files are checked by path, then opened by path

- **Evidence:** `settings.rs:444–457` and `gpu.rs:402–414` call `symlink_metadata`, then `read_to_string`, which follows a link swapped in between and reads past the size checked.
- **Effect:** only the service's own account (the service, or the GPU helper) can write the 0700 folder, so no privilege boundary is crossed; at most the same account could make its own start hang on a FIFO. CWE-367, CWE-59.
- **Recommendation:** open with `O_NOFOLLOW | O_NONBLOCK`, check the opened file's metadata and read at most the limit plus one. A hardening with no behaviour change, for the Rust review (Sub-phase 4) if it wants it; not done here, because the defect it prevents can't be reached from outside the account.

#### SEC-10: A watcher that fails its check keeps its slot

- **Evidence:** a watcher that stops passing polkit stays in the list, skipped, until it leaves the bus (`watchers.rs:115`); the caps are 8 per user and 32 in all (`watchers.rs:7`, `:10`).
- **Effect:** an account that was once the active session can keep 8 slots for as long as it stays connected; four such accounts would leave none for the next user's settings app (`TooManyWatchers`). On a PC with one user at a time (owner, 2026-10-26) this is unlikely.
- **Recommendation:** keep it, or let a new caller take the slot of the longest-failing watcher of another user when a cap is reached. The owner's design (Q6).

#### SEC-11: The development PC's root steps trust the owner's checkout

- **Evidence:** `odc-dev`'s root step reads each file from the checkout with `fs::read`, which follows links, and installs it as root (`tools/dev/src/install.rs:29`); `odc-e2e --dev-interface` runs its own binary from `target/` as root through pkexec (`crates/odc-e2e/src/dev_interface.rs:473`).
- **Effect:** a process of the owner's account that wins a race with the owner's password could install another file or binary as root; but such a process can already change the checkout's udev rule or units, which the root step installs anyway. This is the design the owner accepted for the development PC (P5-03, OV-17: build as the user, only the root step through pkexec). Nothing ships.
- **Recommendation:** none beyond the accepted design; a note.

#### SEC-12: CI's checkout keeps its token, and CI builds without `--locked`

- **Evidence:** `.github/workflows/ci.yml:23`, `:46`, `:58` use `actions/checkout` with `persist-credentials` at its default, which stores the token for later steps (its README: "now stores credentials in a separate file under $RUNNER_TEMP"); `ci.yml:30`, `:32` run clippy and the tests without `--locked`.
- **Effect:** every dependency's build script that CI runs could read the job's token; it is read-only (`permissions: contents: read`) and expires with the job, so the gain is small. Without `--locked`, CI would quietly test a resolved graph if `Cargo.lock` ever fell behind `Cargo.toml`; the package's `--frozen` build would still catch it.
- **Recommendation:** `persist-credentials: false` on the three checkouts, and `--locked` on CI's cargo commands, applied at the sign-off, when CI runs and can prove them (Q7). Not changed here: no CI run can validate a workflow change during the phase.
- **Done (Sub-phase 9, 2026-12-07):** fixed in `2c6efff`; the owner chose to commit it now and let the sign-off's CI run prove it (plan D14, Q7: "all as recommended", 2026-12-04). The three checkouts set `persist-credentials: false`, an input of `actions/checkout` at the pinned v7.0.1 (its README and `action.yml` at that tag, whose commit is the pinned hash: "Whether to configure the token or SSH key with the local git config", default true). `--locked` is on every cargo command that resolves the crates: `cargo deny --locked check` (a common option, given before the subcommand), clippy, both test steps and the app's end-to-end run, beside the documentation and the guard's history, which the Rust follow-up had given it. `cargo fmt` takes no `--locked` (its own help) and resolves nothing: it reads the workspace with `cargo metadata --no-deps`. Each command passed here with the lock file as committed. AGENTS.md and the PRD's CI supply chain row say so.

#### SEC-13: The PKGBUILD's source check waits for the release key

- **Evidence:** `packaging/arch/PKGBUILD:41–44`: `?signed`, `validpgpkeys=()`, `sha256sums=('SKIP')`, with the comment that Phase 13 sets the key's fingerprint and the checksum. makepkg, with an empty `validpgpkeys`, fails a signature whose key the builder's keyring doesn't trust ("the public key %s is not trusted", the installed `/usr/share/makepkg/integrity/verify_signature.sh:90`), so a build from a published tag fails closed until then.
- **Recommendation:** none now; Phase 13's first release must fill both before the tag is announced (PRD, Release source).

#### SEC-14: ARC-03, the availability side: no refused caller can stall the D-Bus side

- **Evidence:** zbus 6.2 spawns a task for each method call (`object_server/mod.rs:499–524`, `spawn` true unless an interface sets it false, `zbus_macros` 6.2 `iface.rs:337`); replies to the service's own calls go to their waiting call by serial (`connection/socket_reader.rs`, `dispatch_pending_reply`), not through the queues that must be polled; the service never waits on a caller, and signals are queued by the bus for each receiver. The new test sends 50 calls whose polkit checks never answer, and the user's `GetState`, `SetMode`, its `StateChanged` and a `Frame` still come in time; with `spawn = false` planted, it fails at once (`crates/odc-service/tests/dbus/refusals.rs`). polkit is asked with flags 0, so it never waits for an authentication agent.
- **Effect:** a caller who may not use OpenDeepCool can't stall it by calls that wait on polkit. Not reading its replies doesn't hold the service either: the service writes them to the bus, which queues them for their receiver (by design; not tested here). What remains is ARC-03 itself: if polkit stops answering everyone, every call waits forever, and the D-Bus side's one-second loop awaits each watcher's check in turn (`dbus.rs:569–592`, `:1332`), so one check that never comes back also stops `StateChanged`, the readings and the sound's re-check for every watcher. Any account can send polkit checks of its own and slow it for every service on the PC; a time limit bounds what that does to OpenDeepCool. Whether dbus-broker ever ends a call that gets no reply is **unverified** (its Deviations page says it relies on its resource accounting rather than timeouts for pending messages).
- **Done:** the test, `7792d12`; the rest is evidence for Q1. No vulnerability proven, so nothing else changed.

#### SEC-15: ARC-05, the privacy side: the service's core dumps are readable by root alone

- **Evidence:** systemd's coredump handler writes each core file 0640 root:root and adds a read ACL for the crashed process's user only when that user isn't a system, dynamic or greeter account (`src/coredump/coredump-submit.c`, `fchmod(fd, 0640)` and `fix_acl`, systemd main, read 2026-11-25). On this PC, `getfacl` on `/var/lib/systemd/coredump/` shows a user ACL on the owner's dumps and none on a system account's. The journal entry carries the backtrace and the process's metadata, not its memory, with the default `Storage=external` (coredump.conf(5)).
- **Effect:** a dump of the service, which in a Music mode holds the last 2048 samples and up to 64 KiB of the pipe, about 0.2 s of sound, is readable by root and members of group root only; root can capture sound anyway. No privacy exposure beyond root. An administrator who sets `Storage=journal` would put dumps in the journal, readable by its readers (wheel, adm, systemd-journal on Arch), as for every program.
- **Done:** evidence for Q2. Turning dumps off (`LimitCORE=0`) would also remove the developer's crash evidence that the PRD's Crash information decision relies on; I don't recommend it.

#### SEC-16: A `RotateScreen()` the service couldn't save wrote no line naming the call or its caller (Sub-phase 9, 2026-12-15)

- **Evidence:** `rotate_screen` returned `save`'s result straight after `changer`, without `logged` (`crates/odc-service/src/dbus.rs:858–861` at `0bb4530`). Every other setter has wrapped its save in `logged` since Phase 7 (`dca9ed3`), and through `Shared::change` since `300b109`, whose comment says "Every setter of the main interface is one". So a failed `RotateScreen()` wrote only `save`'s own error line, each time. The orchestrator's check of this review's follow-up found the contract's clause that a failed call's line counts "within each user's limit" (`docs/spec/dbus.md:163`, from `f5d5f84`) untrue for `save`'s and `attach`'s own error lines; reading `save`'s callers behind it, I found this one. A probe, a temporary test removed without a commit, confirmed it: with the settings store unwritable, two failed `SetRotation(1)` calls wrote an error line each and one notice naming the call and its caller; two failed `RotateScreen()` calls wrote an error line each and nothing else, and the minute's count left them out.
- **Effect:** for a failed rotation, the journal said that the settings couldn't be saved, but not which call failed or who made it, and the limit on refused calls' lines never counted it. Only a caller polkit allows reaches a save, and a save fails only when the service's own state directory can't take the file (section 10), so nothing could flood the journal or get round the limit: one setter's line was incomplete. CWE-778.
- **Done (Sub-phase 9, 2026-12-15):** fixed in `68af156`: `rotate_screen` goes through `Shared::change`, as every other setter does. Only the journal changes: the answer, the error and the settings are as before, and the save's error line still comes each time. The new test (`crates/odc-service/tests/dbus/refusals.rs`) fails two rotations on an unwritable store. It requires `Failed` both times, nothing applied, the error line twice, the call's line once (`RotateScreen from … (user N) refused: the settings can't be saved: …`) and the count a minute later. On the unchanged service it failed ("the call's line, once in its minute", left: []). The contract's clause now says which lines count within the limit (`22e9545`).

## 6. Evidence

- **Each fix's test failed before its fix** (the fix's file saved, the committed one restored, the test run, the fix put back; `git status` showed only the intended files afterwards):
  - SEC-03: `every_method_refuses_a_caller_polkit_refuses_and_tells_it_nothing` panicked with "refused-load: AttachAudio: Err(AudioNotWanted("mode 1 is shown; sound is taken only in the Music modes, 13 to 16 and 18 to 26"))".
  - SEC-14: `checks_that_never_answer_keep_only_their_own_calls_waiting` failed with `spawn = false` planted on the main interface (only the first held call reached polkit).
  - SEC-05: `a_counter_above_its_own_range_starts_a_new_interval` panicked at `powercap.rs:115` with "attempt to subtract with overflow".
  - SEC-04: `the_state_directory_keeps_the_display_service_s_mode` failed on the old unit.
  - SEC-02: `a_listed_value_on_a_hash_line_of_the_message_is_refused_at_commit_and_at_push` failed on the old guard ("accepted"); in a throwaway repository with the old guard's binary as its pre-push hook, a `--no-verify` commit with a `#` line holding a made-up listed value was pushed, and the bare remote's `main` showed the line; the new binary refused the same push.
  - SEC-06: `a_listed_value_in_a_file_name_or_a_pushed_ref_name_is_refused` failed on the previous guard ("accepted").
  - SEC-01: `cargo deny check advisories` without the three ignores: the old configuration "advisories ok"; the new one "advisories FAILED" with `error[unmaintained]` for `zvariant`, `zbus_names` and `zvariant_derive`.
- **Read-only checks on this PC:** `systemd-analyze security --offline=true` for the three units (section 3); `systemctl show` of both units' `StateDirectoryMode`; `stat` of the state directory (0700 at the time); `getfacl` of existing core dumps; the system bus is dbus-broker (`dbus.service` → `dbus-broker.service`); `/usr/share/dbus-1/system.conf`'s default policy.
- **Privacy sweep:** every tracked path, every ref and every commit message of the repository compared, letter case ignored, with the local list (24 values): no hit. Committed documents searched for capability lists and driver names next to "real", "this PC" or lists of fakes: only SEC-07's three passages.
- **CI pins:** GitHub's REST API, `git/ref/tags/v7.0.1` of `actions/checkout` and `v5.3.0` of `jdx/mise-action`: the pinned hashes, and both are the latest releases (2026-07-20 and 2026-11-21).
  - **(sign-off, 2026-12-16)** `v5.3.0` is no longer `jdx/mise-action`'s latest release: v5.6.2 (2026-12-16) is, and CI now pins it; `v7.0.1` is still `actions/checkout`'s. The checks are in section 9.

## 7. Proposed improvements and their justification

| Improvement | Why | Status |
|---|---|---|
| Both advisory scopes set to `all` | `deny.toml`'s own policy; cargo-deny's new defaults; CWE-1395 | Done, `ddabef9` |
| The guard checks `#` lines | git keeps them (git-commit(1)); rule 10 | Done, `adb9ce4` |
| polkit first in `AttachAudio()` | `dbus.md`, Who may call; OWASP Authorization | Done, `6b49644` |
| A refusal test over every method | AGENTS.md rule 5: what each entry point must refuse | Done, `6b49644` |
| The GPU-rank unit names 0700 | systemd.exec(5); FILES.md | Done, `a5b4e3f` |
| An out-of-range counter starts a new interval | impossible readings draw dashes; overflow checks abort | Done, `6c72ab2` |
| The guard checks names | rule 10 covers everything published | Done, `48ece20` |
| The report's slip removed | rule 10, drivers tied to the owner's PC | Done, `99ab7eb` |
| A test that a held check holds up no one | ARC-03's availability side; guards zbus's per-call tasks | Done, `7792d12` |
| A time limit on the service's own calls, the D-Bus side in the watchdog | ARC-03 | Q1 (the architecture review's) |
| An exit instead of a panic when the bus goes | ARC-05 | Q2 (the architecture review's) |
| The entry-points table's Phase 12 update | ARC-06; rule 5's reference | Q3, drafted in Appendix A |
| Rate-limited refusal lines | OWASP Logging; journald's per-service limit | Q5 |
| `O_NOFOLLOW` reads of the state files | CWE-367; no boundary crossed | For Sub-phase 4, optional |
| CI: `persist-credentials: false`, `--locked` | least privilege; the lock file | Q7, at the sign-off |

## 8. Changes actually implemented

1. **`AttachAudio()` asks polkit first** (`6b49644`): `crates/odc-service/src/dbus.rs`; the new `crates/odc-service/tests/dbus/refusals.rs` and its module line in `main.rs`; the attach test's expected polkit questions (`tests/dbus/audio.rs`); `docs/spec/dbus.md`, Who may call.
2. **A held polkit check holds up no other caller** (`7792d12`): the fake polkit of `tests/dbus/main.rs` can hold a caller's questions; the test in `refusals.rs`.
3. **An out-of-range power counter starts a new interval** (`6c72ab2`): `crates/odc-sensors/src/powercap.rs`, the test in `crates/odc-sensors/tests/cpu_power.rs`, `docs/spec/sensors.md` (CPU Power's rule).
4. **The GPU-rank unit keeps 0700** (`a5b4e3f`): `packaging/systemd/opendeepcool-gpu-rank.service`, `crates/odc-gpu-rank/tests/unit_file.rs`.
5. **Both advisory scopes in every crate** (`ddabef9`): `deny.toml`.
6. **The guard checks every kept message line** (`adb9ce4`): `tools/guard/src/checks.rs` (`check_message` up to the scissors line, `check_recorded`), `main.rs`, `tests/hooks.rs`.
7. **The guard checks names** (`48ece20`): `checks.rs` (`check_ref`, a file's name in `check_file`), `main.rs` (each pushed ref), `tests/hooks.rs`.
8. **The report's slip** (`99ab7eb`): `docs/prp/reports/phase-11a-settings-app-ui-review.report.md`, three passages.

**Sub-phase 9, 2026-12-07** (the follow-up for the owner's answers, plan D14):

9. **One journal line a minute for each refused user** (`f5d5f84`, SEC-08, Q5): the new `crates/odc-service/src/refusals.rs` (`Refusals`, `Caller`, `LeftOut`, `MINUTE`, `CALLERS`) and its module line in `lib.rs`; `dbus.rs` (`Shared::refusal` asks the bus for the caller's user, names it in the line and asks the limiter whether to write it; `left_out` writes the counts from the check each second; an injected `Clock` in `Parts`; `changer` and `begin_test` let go of their lock before the refusal asks the bus for the user); `service.rs` (the system's clock); the tests' fake clock and `after_checks` in `tests/dbus/main.rs`, two new tests in `refusals.rs`, one in `time_limit.rs`, and the expected lines of `settings.rs`, `time_limit.rs` and the SEC-14 test; `docs/spec/dbus.md` (Who may call, a new point; Errors, one sentence); `docs/design/settings-app.md` (D75's note on the journal, one sentence).
10. **The contract's text names every `NotAuthorized`** (`13ac48c`, the UI/UX follow-up's spec gap): `docs/spec/dbus.md`'s errors table, `odc-ipc`'s `Error::NotAuthorized` comment and the design's note on that table. Text only: the names and the answers are unchanged.
11. **CI's checkouts and cargo commands** (`2c6efff`, SEC-12, Q7): `.github/workflows/ci.yml`; AGENTS.md (CI's two commands, as now spelled); the PRD's CI supply chain row (the owner's Q7).
12. **A test for a watcher whose user the bus doesn't give** (`e58c767`): `crates/odc-service/tests/dbus/refusals.rs`. Rule 5 asks for a test of each refusal, and the entry points' update names this one.
13. **The entry points' Phase 12 update** (`3530e36`, ARC-06, Q3): `docs/prp/solution-reviews/project-overview.review.md`, a new section after the Phase 11a update; the table above it unchanged.

What changed in behaviour: only the service's journal. A refused call's line now names the caller's Unix user, and each user gets its first refusal's line, then at most one line a minute with the count of the rest. Every D-Bus answer, name, method and error, the settings, the frames and the app are as before.

What changed in behaviour, each for a defect the report proves: a refused caller gets `NotAuthorized` from `AttachAudio()` outside the Music modes, where it got `AudioNotWanted` (the D-Bus contract's names, methods and errors are unchanged); an out-of-range energy counter gives dashes for a second instead of a crash; the state directory stays 0700; the audit and the guard refuse more. No frame, setting key, polkit action id or installed path changed; the GPU-rank unit gained one line.

**Sub-phase 9, 2026-12-15** (the orchestrator's check of the follow-up, plan D10):

14. **A `RotateScreen()` the service can't save writes the call's line** (`68af156`, SEC-16): `crates/odc-service/src/dbus.rs`, `rotate_screen` through `Shared::change`; the new test in `crates/odc-service/tests/dbus/refusals.rs`.
15. **The contract's clause on failed calls** (`22e9545`): `docs/spec/dbus.md`, the paragraph under the errors table. Item 9's commit had written that a failed call's line counts within each user's limit. Only the call's own line does: settings the service can't save, and a pipe or reader thread it can't make for `AttachAudio()`, also write an error line each time, outside the limit. The orchestrator's check found the clause, and SEC-16 was behind it. Text only: the names and the answers are unchanged.

What changed in behaviour: only the service's journal. A `RotateScreen()` the service can't save now also writes the call's line, which names the call, the caller's bus name and its user, within the caller's limit. The save's error line comes each time, as before. Every D-Bus answer, name, method and error, the settings, the frames and the app are as before.

**CI's pinned actions (sign-off, 2026-12-16)**, for AGENTS.md's sign-off rule: "At sign-off, CI's pinned actions are checked for newer releases and their hashes updated (owner, 2026-10-27)":

16. **`jdx/mise-action` to v5.6.2** (`7fb2538`): `.github/workflows/ci.yml`, the three `uses:` lines of the `test`, `ui` and `privacy` jobs, now `jdx/mise-action@409a78585f16b1cb5a75497118d8054c35839b01 # v5.6.2`, the commit the tag names in the action's own repository. `actions/checkout` stays at v7.0.1, still its newest release. Nothing else in the workflow changed: none of the five releases after v5.3.0 needs a change for the way CI calls the action (section 10, "CI's pins, judged").

What changed in behaviour: nothing in OpenDeepCool. CI's three jobs run a newer mise-action, which picks, downloads, verifies, caches and exports mise more strictly (section 10).

## 9. Tests and validation results

All on this PC, one at a time. The guard ran fmt, clippy, the whole test suite and the udev rules check for each commit that touched code, packaging, the guard or the contract; `deny.toml` and the report's commits ran none, as intended.

| Check | Result |
|---|---|
| `cargo test --workspace`, final tree (`99ab7eb`) | Passed: 760 passed, 0 failed, 6 ignored, 116 suites (753 after Sub-phase 2: seven new tests) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed, no warning (by hand before each commit, and by the guard) |
| `cargo fmt --all --check` | Passed (the guard refused the GPU-rank commit's first attempt for formatting; it was formatted and committed; nothing was skipped) |
| `cargo build --workspace` | Passed |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | Passed, 2 of 2, through the guard at each code commit |
| `cargo deny check` | Passed: advisories, bans, licenses and sources ok, **no warning** (the baseline's three `advisory-not-detected` warnings are gone) |
| `cargo run --locked -p odc-guard -- history` | Passed: 413 commits checked, 0 binary files in the tree |
| `cargo run -p odc-e2e -- --only sensors` with this PC's sensor capabilities (`docs/local/`) | Passed, 11 of 11: every sensor this PC has real, the other GPU drivers through fakes; the sensor thread's work 0.100 % of one core |
| `cargo run -p odc-e2e -- --only gpu-rank` with this PC's GPU capability | Passed, 6 of 6: real where this PC has the device, through fakes otherwise |
| `cargo run -p odc-e2e -- --only package --require container`, on `99ab7eb` with a clean tree | Passed, 26 of 26, container real: built the AUR way and the GitHub way with `check()`, which runs every new test; the AUR builds alike byte for byte; all 18 paths of FILES.md with their modes; installed, upgraded and uninstalled both ways, the root as before; the signed-tag checks; the host's power counters as they were |
| `systemd-analyze security --offline=true`, the three units after the changes | 0.4, 0.4 and 0.6, all SAFE, as before |
| The new tests against their faults | Each failed as it should (section 6) |

**Not run, and why:** layer 2 (no change to `odc-protocol`'s encoding or to what `odc-render` draws); `odc-bindings --check` (no change to its inputs); the app's weston tests and `--only app` (no change to `odc-app` or `odc-ui-e2e`).

**Deferred to Sub-phase 10** (plan D1; each needs the owner's password while the package is installed):

- `--only service`: the packaged service's `AttachAudio()` refusals against the real polkit (SEC-03);
- `--only music`: the session's helper attaching in a Music mode on the real bus, with polkit asked first (SEC-03);
- after `pkexec pacman -U` of the final package: `systemctl show opendeepcool-gpu-rank.service -p StateDirectoryMode` gives 0700, and the folder stays 0700 after a run of the helper (SEC-04);
- `--only device`, `--only display`, `app_real` and the full run, as for every specialist; none of my changes touches the cooler's path or the app.

**Sub-phase 9, 2026-12-07.** All on this PC, one at a time; the guard ran build, the whole test suite, clippy, fmt, the documentation and the udev rules check for each commit but the entry points' update, which touches no code or document the tests read ("no Rust checks", as intended).

| Check | Result |
|---|---|
| `cargo test --workspace`, final tree (`3530e36`) | Passed: 829 passed, 0 failed, 6 ignored, 119 suites (819 at the start: nine new in `f5d5f84`, six of the limiter's own, three D-Bus ones; one in `e58c767`) |
| `cargo test -p odc-service --lib --test dbus` | Passed: 9 and 56 |
| The refusal tests, repeated | `refusals`, `time_limit` and `settings` five times after `f5d5f84`, 8 of 8 each, 7.0 s; `refusals` three times after `e58c767`, 5 of 5 each |
| The new tests against their faults | The twelve-connection test on the old service: twelve lines ("left: 12, right: 1"). The unknown-watcher test against a service that took an unknown user as user 0: failed at its first assertion. Both restored and passing |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, no warning (the first run found `cloned_ref_to_slice_refs` in a new test; fixed before the commit) |
| `cargo fmt --all --check` | Passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items` | Passed both ways, no warning |
| `cargo deny --locked check` | Passed: advisories, bans, licenses and sources ok, exit 0 |
| CI's changed commands, run here with `--locked` | `cargo clippy --locked …` passed; `cargo test --locked --workspace --no-run`, `cargo test --locked -p odc-app --features weston-tests --no-run` and `cargo build --locked -p odc-e2e` built with the lock file as committed |
| `cargo run -p odc-guard -- history` | Passed: 533 commits checked, 0 binary files in the tree (before this report's commit) |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | Passed, 2 of 2 |

**Not run, and why:** the app's weston tests and `--only app` (no change to `odc-app` or `odc-ui-e2e`: only the design's text and the contract's comment changed); the package test (no change to `packaging/`); layer 2, `odc-bindings --check`, `--only sensors` and `--only gpu-rank` (no change to their crates).

**Deferred to Sub-phase 10:**

- `--only service` (needs `--dev-interface` and the owner's password): the limiter and its lines against the real bus and polkit, in the packaged service;
- the CI run at the phase's sign-off: the three checkouts without a kept token, and every cargo command with `--locked` (Q7);
- `--only device`, `--only display`, `--only music`, `app_real` and the full run, as for every specialist; none of these changes touches the cooler's path, the sound path or the app's code.

**Sub-phase 9, 2026-12-15.** All on this PC, one at a time. The guard ran fmt, clippy, the documentation, the whole test suite and the udev rules check for the fix and for the contract's clause; this report's commit touches no code or document the tests read.

| Check | Result |
|---|---|
| The probe: a temporary test of failed saves, removed without a commit | Two failed `SetRotation(1)`: an error line, the call's notice, an error line. Two failed `RotateScreen()`: two error lines and nothing else. A minute later, one count line, of 1 call, for `SetRotation(1)` alone |
| The new test on the unchanged service | Failed as it should: "the call's line, once in its minute", left: [] (its two error lines were there) |
| The new test after the fix | Passed 5 times out of 5, about 3 s each |
| `cargo test -p odc-service --lib --test dbus` | Passed: 9 and 57 (56 before) |
| `cargo test --workspace`, after the fix | Passed: 830 passed, 0 failed, 6 ignored, 119 suites (829 at the start, plus the new test) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, no warning; run again after touching `dbus.rs`, to see it check `odc-service`, `odc-e2e` and `odc-audio` |
| `cargo fmt --all --check` | Passed |
| `cargo test -p odc-ipc`, after the clause | Passed: 4 and 11 (its contract test reads `dbus.md`) |
| The guard, for `68af156` and for `22e9545` | Passed both times: fmt, clippy, the documentation, the tests (830 passed, 0 failed, 6 ignored, 119 suites) and `udevadm verify` (2 of 2) |
| `cargo run -p odc-guard -- history` | Passed: 536 commits checked, 0 binary files in the tree (before this report's commit) |

**Not run, and why:** the app's weston tests and `--only app` (no change to `odc-app` or `odc-ui-e2e`); layer 2, `odc-bindings --check`, `--only sensors`, `--only gpu-rank` and the package test (no change to their crates or to `packaging/`); `cargo deny` (no change to the dependencies).

**Deferred to Sub-phase 10:** `--only service` (needs `--dev-interface` and the owner's password): `RotateScreen()` through `Shared::change` on the real bus and polkit, in the packaged service. A settings store that fails can't be made there without root, so the failure's lines stay proven in process.

**CI's pinned actions (sign-off, 2026-12-16).** Read-only calls to GitHub (`gh api`, `git ls-remote`, `gh run view --log`) from about 16:28 UTC, then the guard's run for the `ci:` commit.

| Check | Result |
|---|---|
| Each action's releases (`releases`, `releases/latest`) and tags (`git ls-remote --tags`) | `actions/checkout`: v7.0.1 (2026-07-20) is the newest. The releases published after it are backports on older major lines (v6.1.0, v5.1.0, v4.4.0, v3.7.0, v2.8.0), and no tag follows v7.0.1. `jdx/mise-action`: v5.4.0 (2026-11-28), v5.5.0 (2026-12-01), v5.6.0 (2026-12-07), v5.6.1 (2026-12-14) and v5.6.2 (2026-12-16, 04:37 UTC) are newer than the pinned v5.3.0; v5.6.2 is `releases/latest`, and no tag follows it |
| Each tag's commit, from the action's own repository: `git ls-remote <repository> refs/tags/<tag> 'refs/tags/<tag>^{}'` | v5.6.2: `409a78585f16b1cb5a75497118d8054c35839b01`. v5.3.0, the old pin: `924e7c586e33d7d4bae9c14e26c5d22e2beb6e78`. v7.0.1: `3d3c42e5aac5ba805825da76410c181273ba90b1`, the pin. No peeled line: the three are lightweight tags, and `git/ref/tags/<tag>` gives the same hashes, each with `object.type` commit |
| Impostor commits: `compare/<commit>...main` in each action's own repository | `409a785` is the tip of mise-action's `main` (`identical`); `3d3c42e` is an ancestor of checkout's `main` (1 ahead, 0 behind). Neither repository is a fork, and GitHub shows both commits' signatures as verified |
| Upstream's checks on `409a785` (`commits/<sha>/check-runs`) | 27 of 27 passed, among them "Check dist/", which rebuilds the bundle that runs (`dist/index.js`) and fails on any difference, "build", and CodeQL's "Analyze (TypeScript)" |
| The notes of v5.4.0 to v5.6.2, `action.yml` at `924e7c5` and `409a785`, and the sources of what acts in CI's case | No change needs a workflow change beyond the hash (section 10, "CI's pins, judged") |
| CI's last run, under v5.3.0 (`a27d4fa`, 2026-11-25), its log | In all three jobs, `mise env --json` printed its JSON (`CARGO_HOME`, `RUSTUP_HOME`, `RUSTUP_TOOLCHAIN` and one PATH entry), with no "Falling back to dotenv format"; mise 2026.11.9 was "Verified … against signed checksums"; `ldd` and `tar` came from the container's `/usr` |
| CI's runs without a cache, 2026-11-17 (v5.2.9) | "Using curl to download mise", then "Verified mise-v2026.11.9-linux-x64.tar.zst against the signed packslip": the container's curl, and the action's own verification |
| The repository's Actions caches (`actions/caches`) | None: the next run installs mise afresh, the newest release past the 24 h delay |
| mise's own releases (`jdx/mise`) | v2026.12.9 (2026-12-15, 11:30 UTC) was the newest past the 24 h delay at the check, above v5.6.2's floor of 2025.11.11 |
| curl(1), the installed manual page | `--proto`, `--proto-redir`, `--connect-timeout`, `--speed-limit`, `--speed-time`, `--max-time` and `--max-filesize`, which v5.6.2 now passes, are all curl options |
| The guard, for `7fb2538` | Passed: fmt, clippy, the documentation, the tests (867 passed, 0 failed, 6 ignored, 119 suites, as at Sub-phase 10) and `udevadm verify` (2 of 2) |
| `cargo run -p odc-guard -- history` | Passed: 554 commits checked, 0 binary files in the tree (before this report's commit) |

**Not run, and why:** the workflow itself, which runs only on GitHub after the push: CI's run there is the proof, for the new pin and for `2c6efff`'s token and lock-file changes alike (Q7). No workflow linter: installing one would write outside the repository. The package test and the end-to-end checks: nothing they cover changed. No test reads `ci.yml`'s content; only the guard's own test names its path, as one that runs the Rust checks.

**Deferred to the push:** CI's run on the pushed branch, which the orchestrator starts and records.

## 10. Remaining concerns and recommendations

- SEC-08 to SEC-13 are recommendations or notes (section 5); SEC-09's hardening is the Rust specialist's to take if wanted.
- ARC-03's and ARC-05's questions (Q1, Q2) now carry this review's evidence: neither is a vulnerability an outsider can trigger.
- Rule 10 is wider than the guard's list: the guard can only refuse the values it is given, so a driver name tied to this PC (SEC-07's kind) still depends on the writer.
- For the code reviewer (Sub-phase 8): the refusal test's method table must grow with the contract; it fails when they differ, on purpose.

### Questions for the owner

1. **Q1, ARC-03 (the architecture review's), with this review's evidence:** no caller who may not use OpenDeepCool can stall its D-Bus side (SEC-14, with a test); a polkit that stops answering everyone still would, for every client, because neither the service's calls nor its one-second loop have a time limit. **Recommendation:** as the architecture review's: a method timeout on the service's own connection (zbus's `method_timeout`), so a silent polkit becomes a refusal with a journal line, and the D-Bus side counted in the watchdog.
2. **Q2, ARC-05 (the architecture review's), with this review's evidence:** the service's core dumps are readable by root alone, so the sound window they may hold exposes nothing beyond root (SEC-15). **Recommendation:** as the architecture review's (exit with an error when the bus goes, instead of a panic), for clarity in the journal, not for privacy; keep core dumps on.
3. **Q3, ARC-06:** may the entry-points table get the dated "Phase 12 update" drafted in Appendix A? **Recommendation:** yes, as written, with the owner's changes.
4. **Q4, SEC-03:** the Phase 9 test said `AttachAudio()` refuses outside the Music modes "before polkit is asked (owner, 2026-10-26)". I read that decision as "sound only in the Music modes", which stands, and the order as the plan's step, so I put polkit first. Was the order meant too? **Recommendation:** keep polkit first: it is the contract's rule for every call.
5. **Q5, SEC-08:** should the service limit its journal lines for refused calls, to the first of each caller and then one a minute with a count? **Recommendation:** yes; journald's per-service limit is the only bound today.
6. **Q6, SEC-10:** should a watcher that has failed its check give its slot to a new caller when a cap is reached? **Recommendation:** no change for a one-seat PC; revisit if several accounts share one.
7. **Q7, SEC-12:** apply `persist-credentials: false` and `--locked` in CI at this phase's sign-off, where the CI run validates them? **Recommendation:** yes.

**Answered (Sub-phase 9, 2026-12-07):** the owner answered all seven "as recommended" on 2026-12-04 (plan D14).

- Q1 and Q2: built by the architecture follow-up (`a3b489a`, `135f579`, `20dcf9e`); the refusal at polkit's limit counts in Q5's lines.
- Q3: applied in `3530e36`, brought up to the end of the phase (Appendix A).
- Q4: confirmed; nothing to correct (section 5, SEC-03).
- Q5: fixed in `f5d5f84` (section 5, SEC-08).
- Q6: no change, as recommended.
- Q7: fixed in `2c6efff`; the sign-off's CI run proves it (section 5, SEC-12).

No new question for the owner.

**Sub-phase 9, 2026-12-15:** no new question either. SEC-16 was fixed as a defect a test proves, the orchestrator's decision under plan D10, and the failures' own error lines stay as they are (below).

**(sign-off, 2026-12-16)** No question holds up the sign-off. One recommendation for after it, GitHub's workflow dependency lockfile, is at the end of "CI's pins, judged" below.

### The Arch Linux follow-up's lead, judged (Sub-phase 9, 2026-12-07)

The two root steps that give the cooler's hidraw nodes back to root (ARL-02, Q9): the package's `post_remove` (`_odc_cooler_nodes`, `bc8672e`) and `odc-dev teardown` (`nodes_to_reset` with `lp360_nodes`, `aaf801b`). **Not a finding; no change.**

- **A replug between the check and the change:** each step checks a node's group (`stat -c %G`; `fs::metadata`), then changes the node by its path (`chown`, then `chmod` or `set_permissions`). If, in those few milliseconds, the cooler were unplugged and another HID device plugged in, and the kernel gave it the same hidraw number, the new device's node would become `root:root` 0600. That only takes access away, from that one device, until its next udev event or replug; it gives no one anything, and it needs a removal run as root at that very moment. The scriptlet's tools work by path; in Rust, an `O_PATH` descriptor could hold the checked node until the change (`fchownat` with `AT_EMPTY_PATH`), but that is more root-only code, which no test here can run as root, for a race only a person at the PC could cause. CWE-367, accepted.
- **Links and planted files:** the node is `/dev/` plus the name the kernel gives the hidraw device (`hidrawN`), from `/sys/class/hidraw`; `/dev` and `/sys` belong to the kernel and root, so no user can put a link or a file there for `chown` to follow. The walk up a device's folders stays below `/sys` (`cd -P` and the prefix check; `canonicalize` and `starts_with`).
- **What it matches:** the LP360's vendor and product IDs, which a USB device reports itself; a device that claims them got the group from the udev rule anyway, and the reset only takes that back. A node an administrator's own rule gave another group stays.
- **Order and chroot:** the nodes are reset before `userdel` and `groupdel`, so the scriptlet's group name still resolves and nothing is left owned by a number a later group could get; never in a chroot, whose `/sys` and `/dev` are the host's. The teardown checks the group by number.

### Remaining notes (Sub-phase 9, 2026-12-07)

- A call without a sender is refused with `NotAuthorized` and no line; no test sends one, since the message bus sets the sender on every call it delivers (the D-Bus Specification, Header Fields: "controlled by the message bus, so it is as reliable and trustworthy as the message bus itself").
- The limiter counts by the user the bus gives, so callers whose user it doesn't give share one entry; on a system bus every connection has one. A local account that can appear as many users (subordinate IDs) fills at most 64 entries and then shares one, so the memory stays bounded.
- The count lines come from the D-Bus side's check each second; if that check stopped, the watchdog restarts the service (`135f579`).

### The failures' own error lines, judged (Sub-phase 9, 2026-12-15)

The orchestrator asked whether it matters that the error lines of `save` and `attach` fall outside the limit. **It doesn't: they stay as they are, and there is no question for the owner.** Q5's answer covers refused calls; these lines record faults.

- **Who reaches them:** only a caller polkit allows. `save` comes after `change-settings` and, on a dev copy, after the check that nobody else holds the test session. `attach` comes after `feed-audio`, and only while a Music mode is shown. The policy grants each action `allow_active` yes, `allow_inactive` no and `allow_any` no (`packaging/polkit/io.github.dtmarangoni.OpenDeepCool1.policy`), so only the active local session gets there. `OverrideAudio()` exists only on a `--dev` copy, for the service's group, after `change-settings`, for the test session's holder. A refused account, SEC-08's case, never reaches any of them: polkit comes first (SEC-03), and the refusal's own line is within the limit.
- **Whether a caller can cause them at will: no.**
  - `save` fails only when the service's own state directory can't take the file. `SettingsStore::store` checks the settings, which the setters' argument checks keep in form, then removes an old temporary file, creates a new one, writes and syncs it, renames it over the settings and syncs the directory. The directory is the service's own (`StateDirectory=opendeepcool`, `StateDirectoryMode=0700`, its account), which no other account can write or replace. A caller without root could only fill the file system the directory is on, a larger denial of service of its own.
  - `attach` fails only when the service can't make a pipe or start its reader thread. pipe(2) fails at the process's descriptor limit, at the system's file limit, or at a per-user hard limit on pipe memory that is off by default; past the soft limit, a user's new pipes are made smaller, not refused (pipe(7)). A thread fails to start when resources or a thread limit run out (pthread_create(3), `EAGAIN`). Each attach replaces the last, whose reader stops within 20 ms (`STOP_CHECK`) and closes its end, and each waits for polkit first, so a caller that attaches in a loop keeps alive only the readers of its last 20 ms.
  - `OverrideAudio()` fails only when its reader thread can't start. The descriptor its caller sends is never what fails: any descriptor is read, and a bad one ends as silence. Its failure writes only the call's line, within the limit.
- **What they say:** the bus-assigned unique name and the OS's error text; no caller-chosen text, so no log injection.
- **Why they stay:** they record faults of the service's own resources, which an administrator should see each time, and journald's per-service limit still bounds them (SEC-08). Counting them with a caller's refusals would hide a fault behind a count.

### CI's pins, judged (sign-off, 2026-12-16)

How CI uses the action: three jobs (`test`, `ui`, `privacy`) on GitHub-hosted `ubuntu-latest` runners, each in an `archlinux:base-devel` container, call `jdx/mise-action` with no `with:` inputs. The workflow's `permissions` are `contents: read`, its checkouts keep no token (`persist-credentials: false`), and it uses no secret. `mise.toml`, the only mise file tracked, has only `[tools] rust`: no `[env]`, and there is no `mise.lock`.

**What each release changes for that use.** From the release notes, `action.yml` at both commits, and the sources at `409a785` (`src/env-export.ts`, `src/download-tool.ts`, `src/release-index.ts`, `src/min-version.ts`, `src/mise-path.ts`, `src/github-token.ts`, `src/packslip.ts`, and the parts of `src/index.ts` that find the tools, unpack the archive and check the signatures), against v5.3.0's environment export:

- **v5.4.0:** mise's data moves to the workspace drive on GitHub-hosted Windows runners only. Its fix, that the action and later steps run the verified mise binary by its full path, with its folder ahead of the shims on PATH, covers CI too.
- **v5.5.0:** the optional `min_version` input, and a security policy. CI sets no input.
- **v5.6.0:** the experimental `cache_tasks` input, off by default.
- **v5.6.1:** `github_token` now defaults to the job's token only on github.com (`github.server_url == 'https://github.com' && github.token || ''`), which is CI's case, so it is the same token as before. The new `github_server_token` is empty there, and the internal `github_job_token` only recognises the job's token outside github.com. The breaking change is for GitHub Enterprise Server alone. The token stays masked, kept to the step and its children, and is not exported (`persist_github_token` stays false).
- **v5.6.2**, point by point:
  - *With `version` unset, mise must be 2025.11.11 or later.* With the default 24 h `minimum_release_age`, the newest mise past it at the check was v2026.12.9, in mise's release index (`https://mise.jdx.dev/releases.tsv`, 696 rows, each in the strict form v5.6.2 now requires) as on its GitHub releases. The repository holds no cache now, so the next run installs mise afresh; CI's last run had used 2026.11.9, also past the floor.
  - *The defaults CI relies on* are the same: `cache`, `env`, `export_path` and `install` true, `minimum_release_age` 24h, `persist_github_token` false, `fetch_from_github` true; the action still runs on node24.
  - *"A failing `mise env` now fails the step":* v5.3.0 ran `mise env --redacted --json` and `mise env --json`, and fell back to `--dotenv` on any error. CI's last run printed the JSON in all three jobs, with no fallback line, so these calls succeed with this `mise.toml`. v5.6.2 also runs `mise version` and `mise env --paths`, and refuses a variable name `GITHUB_ENV` can't hold or a PATH with a line break. CI's variables are `CARGO_HOME`, `RUSTUP_HOME` and `RUSTUP_TOOLCHAIN`, and its one PATH entry is in the PATH mise computes.
  - *`[env]` can no longer read the action's token during the export:* there is no `[env]`.
  - *The container's tools:* the action now looks up `tar`, `zstd`, `curl`, `wget` and `ldd` on a PATH without mise's data directory (`src/mise-path.ts`). CI's come from the container's own packages, as the logs show (`/usr/sbin/ldd`, `/usr/sbin/tar`, and the curl that pacman installs). The `tar` arguments are the same (`--zstd -xf`). curl gets limits: https only, also after a redirect, a 30 s connection timeout, a stop when a transfer stays under 1 KiB/s for a minute, and caps on time and size, all of them curl options. The signatures are checked inside the action, not by a container tool: minisign through Node's `crypto` with mise's key built in, and the packslip, which must be signed by mise's own release workflow for that tag. The hosts it reaches are those of v5.3.0: `github.com`, `mise.jdx.dev`, and Sigstore's trust metadata for the packslip check, which CI's runs already passed with v5.2.9.
  - *The self-hosted runners' points* don't apply: CI uses GitHub-hosted runners.
  - Its stricter failures (a stalled or oversized download, an index row it can't read, a restored binary that changed) stop CI's step instead of passing it, so CI's run would show them.

**The release's age, judged: sound for this CI, so the pin is v5.6.2.** It was published 2026-12-16 at 04:37 UTC, about 12 hours before this check; its changes were merged on 2026-12-14 (#776 to #781).

- **What it can reach:** the job's token, with `contents: read` and every other scope `none` (GitHub's workflow syntax: "If you specify the access for any of these permissions, all of those that are not specified are set to `none`"); no secret, since the workflow uses none; no token kept by a checkout; the job's own container, on a runner GitHub describes as "ephemeral and clean isolated virtual machines"; and the repository's Actions cache, which later CI runs restore. Nothing CI makes is published: the package is built by makepkg on the user's PC from the release tag (SEC-13). The worst a bad release could do is use the read-only token while the job runs, give CI a wrong result, or leave a cache entry that misleads a later CI run. The commit guard runs fmt, clippy, the documentation and the tests on every commit that touches code, on the owner's PC, before CI.
- **What it gains:** v5.6.2 hardens CI's own configuration, `version` unset with the default cache: a mise the unsigned index names must always pass the packslip or the signed checksums, an old or malformed index entry can no longer turn the check off, and a restored mise cache is checked before the action trusts it. Staying on v5.6.1 would keep the weaknesses v5.6.2 fixes in this configuration.
- **What was checked:** the pinned commit is the one its tag names and the tip of the action's own `main`; GitHub shows its signature as verified; upstream's 27 checks passed on it, "Check dist/" among them, which ties the bundle that runs to the sources read here; the release notes match those sources.
- **What is left:** a harmful change that no one has noticed yet in a release this fresh, limited to the reach above. I read the changes that act in CI's case, not the whole bundle (`dist/index.js`, 4,843 lines added and 2,060 removed): that it matches the sources rests on upstream's "Check dist/" (**unverified** here).

**Impostor commits.** The concern holds. GitHub's own guidance says: "When selecting a SHA, you should verify it is from the action's repository and not a repository fork" (Secure use reference). zizmor's `impostor-commit` audit gives the reason: "a commit that exists only in a fork can be referenced via its parent's `owner/repo` slug". The safeguard here: each hash is the one its tag names in the action's own repository (`git ls-remote` of that repository), and the compare API places it on that repository's `main`.

**For after the sign-off (a recommendation, not a question that holds it up):** GitHub now documents workflow dependency lockfiles. `.github/workflows/actions.lock`, made by the `gh actions-lock` extension, records each action's tag, commit and repository identity, and "A commit that exists only in a fork, or that's no longer reachable from that branch or tag, is rejected when the workflow runs". GitHub calls a lockfile "the strongest protection available", which "supersedes SHA pinning"; mise-action adopted one itself (`c01bfd3`). It would change AGENTS.md's sign-off rule and needs a GitHub CLI extension on the owner's PC, so it is the owner's decision. Recommendation: weigh it in Phase 13, with the releases.

### Scope overlap

- `odc-sensors`' arithmetic (SEC-05): an impossible reading that aborted the service is the brief's "panics an outsider can trigger"; the fix is three lines and its test.
- `tools/guard/` (SEC-02, SEC-06): the guard as a privacy control is in this review's brief.
- The Phase 11a report (SEC-07): a completed phase's record, edited only to remove a privacy slip, as the rules allow.
- `docs/spec/dbus.md` and `docs/spec/sensors.md`: one sentence each, describing the fixed behaviour, as rule 11 of the brief asks.
- Nothing of the app's look, the Rust idiom or the Arch packaging practice was changed.

**Sub-phase 9, 2026-12-07:**

- `docs/design/settings-app.md`, two sentences of D75's notes ("Why both are true" and "What `docs/spec/dbus.md` says"): the design's account of the service's journal and of the contract's errors table, brought in line with the limiter and the corrected table. No word, look or layout of the app changed; for the designer to review if it wants.
- AGENTS.md: the commit guard's line spells CI's two commands as CI now runs them. The PRD's CI supply chain row records the owner's Q7.
- `crates/odc-ipc/src/lib.rs`: `NotAuthorized`'s comment, the contract's text, not the contract.
- `docs/prp/solution-reviews/project-overview.review.md`, a completed phase's review: the one edit the owner approved (Q3).
- The architecture follow-up's `Shared::refusal`, which the limiter now lives in, as its hand-back asked.

**Sub-phase 9, 2026-12-15:**

- `crates/odc-service/src/dbus.rs`, `rotate_screen`: the D-Bus side, whose `Shared::change` the clean-code review wrote (`300b109`). The journal of refused and failed calls is SEC-08's, so the fix is within this review's brief; the call's answer is unchanged.
- `docs/spec/dbus.md`: one paragraph, the contract's text, not the contract.

**(sign-off, 2026-12-16)** None: CI's pins are in this review's brief (SEC-12, Q7), and only `.github/workflows/ci.yml`'s three `uses: jdx/mise-action` lines changed.

## 11. Git commit information

| Commit | Subject |
|---|---|
| `6b49644` | fix: Phase 12 security, AttachAudio asks polkit before it says whether a Music mode is shown |
| `7792d12` | test: Phase 12 security, a caller whose polkit checks never answer holds up no other caller |
| `6c72ab2` | fix: Phase 12 security, a power counter above its own range starts a new interval instead of stopping the service |
| `a5b4e3f` | fix: Phase 12 security, the GPU-rank helper keeps the shared state directory at 0700 |
| `ddabef9` | build: Phase 12 security, cargo deny reports unmaintained and unsound crates anywhere in the graph again |
| `adb9ce4` | fix: Phase 12 security, the commit guard checks the lines of a message that start with # |
| `48ece20` | fix: Phase 12 security, the commit guard checks file names and pushed branch and tag names |
| `99ab7eb` | docs: Phase 12 security, the Phase 11a report names this PC's devices by role, not by driver |
| This report's own commit (a commit can't name its own hash; the tracking file lists it) | docs: Phase 12 security review, the report of Sub-phase 3 |

**Sub-phase 9, 2026-12-07**, in order, on `phase-12-deep-review` after `5fc455d`:

| Commit | Subject |
|---|---|
| `f5d5f84` | fix: Phase 12 security, a refused account gets one journal line a minute, not one for each call |
| `13ac48c` | docs: Phase 12 security, the contract lists every case in which the service answers NotAuthorized |
| `2c6efff` | ci: Phase 12 security, CI's checkouts keep no token and its cargo commands use Cargo.lock as committed |
| `e58c767` | test: Phase 12 security, Watch() and WatchFrames() refuse a caller whose user the bus doesn't give |
| `3530e36` | docs: Phase 12, the entry points' update says what each one refuses at the end of the deep review |
| These additions' own commit (the tracking file lists it) | docs: Phase 12 security review, the Sub-phase 9 follow-up for Q3, Q4, Q5 and Q7 |

**Sub-phase 9, 2026-12-15**, in order, on `phase-12-deep-review` after `0bb4530`:

| Commit | Subject |
|---|---|
| `68af156` | fix: Phase 12 security, a RotateScreen() the service can't save writes the call's journal line, as every setter does |
| `22e9545` | docs: Phase 12 security, the contract says which journal lines of a failed call count within each user's limit |
| These additions' own commit (the tracking file lists it) | docs: Phase 12 security review, the Sub-phase 9 correction of a failed call's journal lines, with SEC-16 |

**CI's pinned actions (sign-off, 2026-12-16)**, in order, on `phase-12-deep-review` after `5da42cc`:

| Commit | Subject |
|---|---|
| `7fb2538` | ci: Phase 12 sign-off, jdx/mise-action to v5.6.2 |
| These additions' own commit (the tracking file lists it) | docs: Phase 12 security review, the sign-off's check of CI's pinned actions |

## 12. Official documentation and technical references

All read on 2026-11-25. The local manual pages are those of the installed packages (systemd 262, git 2.56, polkit, dbus-broker).

- systemd.exec(5), <https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html>: `StateDirectory=` ("The innermost specified directories will have their access mode adjusted to the what is specified in … StateDirectoryMode="), `StateDirectoryMode=` ("Defaults to 0755"), `ProtectClock=` ("DeviceAllow=char-rtc r is implied"), the sandboxing options of section 3.
- systemd-analyze(1), `security --offline=`, <https://www.freedesktop.org/software/systemd/man/latest/systemd-analyze.html>.
- systemd.resource-control(5), `DeviceAllow=` and `char-<group>`, <https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html>.
- systemd-coredump(8) and coredump.conf(5), <https://www.freedesktop.org/software/systemd/man/latest/systemd-coredump.html>, <https://www.freedesktop.org/software/systemd/man/latest/coredump.conf.html>: storage, `Storage=external` by default; and systemd's source, `src/coredump/coredump-submit.c` on `main`, <https://github.com/systemd/systemd/blob/main/src/coredump/coredump-submit.c>: `fchmod(fd, 0640)`, `fix_acl` skips system, dynamic and greeter users and nobody.
- journald.conf(5), `RateLimitIntervalSec=`, `RateLimitBurst=` ("Defaults to 10000 messages in 30s", "applied per-service"), <https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html>.
- dbus-daemon(1), policies (`send_interface` with `send_destination`), <https://dbus.freedesktop.org/doc/dbus-daemon.1.html>; the D-Bus Specification, message routing and `GetConnectionCredentials`, <https://dbus.freedesktop.org/doc/dbus-specification.html>; `/usr/share/dbus-1/system.conf`, the system bus's default policy.
- dbus-broker-launch(1) (local: "fully compatible to … dbus-daemon(1), supporting the same configuration syntax"), and dbus-broker's Deviations, <https://github.com/bus1/dbus-broker/wiki/Deviations>.
- polkit(8), `org.freedesktop.policykit.owner` ("If this annotation is not specified, then only root can query whether a client running as a different user is authorized"), <https://polkit.pages.freedesktop.org/polkit/polkit.8.html>; pkexec(1), the minimal environment, `PKEXEC_UID`, `org.freedesktop.policykit.exec.path` and `.argv1`, <https://polkit.pages.freedesktop.org/polkit/pkexec.1.html> (both read as the local manual pages).
- udev(7), `RUN{type}`, <https://www.freedesktop.org/software/systemd/man/latest/udev.html>.
- The Linux kernel, powercap, `max_energy_range_uj (ro)`: "Range of the above energy counter in micro-joules", <https://docs.kernel.org/power/powercap/powercap.html>.
- git-commit(1), `--cleanup` (`strip`, `whitespace`: "Same as strip except #commentary is not removed", `scissors`, `default`), <https://git-scm.com/docs/git-commit>; githooks(5), `commit-msg` and `pre-push`, <https://git-scm.com/docs/githooks>.
- The cargo-deny book, advisories configuration (`unmaintained`, `unsound`: `workspace` "will only fail if they apply to a crate which is a direct dependency of one or more workspace crates"), <https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html> (through Context7, `/websites/embarkstudios_github_io_cargo-deny`); cargo-deny's changelog, 0.19.0 and 0.22.0, <https://github.com/EmbarkStudios/cargo-deny/blob/main/CHANGELOG.md>.
- RustSec advisories RUSTSEC-2026-0370, -0371, -0372 (`informational = "unmaintained"`, `patched = []`), <https://rustsec.org/advisories/RUSTSEC-2026-0370.html> and the two after it, read from the advisory database cargo-deny fetched.
- Arch Linux, the `cargo-deny` package, 0.22.1-1, built 2026-11-24, <https://archlinux.org/packages/extra/x86_64/cargo-deny/>.
- zbus 6.2.0, as Cargo fetched it from crates.io: `src/object_server/mod.rs` (a task per call, "Missing interface"), `src/connection/mod.rs` ("When the queue is full, no more messages can be received until room is created for more"), `src/connection/socket_reader.rs` (replies by serial); `zbus_macros` 6.2.0, `src/iface.rs` (`spawn` defaults to true).
- The Rustonomicon, FFI, <https://doc.rust-lang.org/nomicon/ffi.html>; the standard library, `std::ptr`, Exposed Provenance, <https://doc.rust-lang.org/std/ptr/index.html>.
- OWASP Cheat Sheet Series: Authorization ("Validate the Permissions on Every Request … an attacker only needs to find one way in"), <https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html>; Logging ("Ensure logging cannot be used to deplete system resources"), <https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html>; Error Handling ("Using error messages that do not provide implementation details is important to avoid information leakage"), <https://cheatsheetseries.owasp.org/cheatsheets/Error_Handling_Cheat_Sheet.html>; Input Validation ("Define what the application accepts and reject values outside those rules"), <https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html>.
- MITRE CWE: CWE-59 Improper Link Resolution Before File Access, CWE-191 Integer Underflow, CWE-203 Observable Discrepancy, CWE-209 Generation of Error Message Containing Sensitive Information, CWE-276 Incorrect Default Permissions, CWE-367 Time-of-check Time-of-use, CWE-693 Protection Mechanism Failure, CWE-779 Logging of Excessive Data, CWE-1104 Use of Unmaintained Third Party Components, CWE-1395 Dependency on Vulnerable Third-Party Component; <https://cwe.mitre.org/data/definitions/209.html> and the same path for each number.
- `actions/checkout`, README (`persist-credentials`), <https://github.com/actions/checkout>; GitHub's REST API, git references, for the two pins.
- makepkg's signature check, the installed `/usr/share/makepkg/integrity/verify_signature.sh` (pacman's): with no `validpgpkeys`, an untrusted key fails.
- **Read on 2026-12-07 (Sub-phase 9):**
  - journald.conf(5), the installed manual page (systemd 262), published at <https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html>: `RateLimitIntervalSec=` and `RateLimitBurst=`, "Defaults to 10000 messages in 30s", "applied per-service", the burst scaled by the free disk space; systemd.exec(5), the installed page, `LogRateLimitIntervalSec=` and `LogRateLimitBurst=`, a unit's own limits, <https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html>.
  - user_namespaces(7), Miscellaneous: user and group IDs passed over a UNIX domain socket to a process in another user namespace "are translated into the corresponding values as per the receiving process's user and group ID mappings", <https://man7.org/linux/man-pages/man7/user_namespaces.7.html>; subuid(5), the installed page (shadow), the subordinate user IDs an account may use.
  - The D-Bus Specification, version 0.43, Header Fields: `SENDER`, "On a message bus, this header field is controlled by the message bus, so it is as reliable and trustworthy as the message bus itself", <https://dbus.freedesktop.org/doc/dbus-specification.html>.
  - `actions/checkout` at v7.0.1, the pinned commit (GitHub's REST API: `git/ref/tags/v7.0.1` is commit `3d3c42e5aac5ba805825da76410c181273ba90b1`): its README ("Set `persist-credentials: false` to opt-out"; v6's note that the credentials are kept in a file under `$RUNNER_TEMP`), <https://github.com/actions/checkout/blob/v7.0.1/README.md>, and its `action.yml` (`persist-credentials`, "Whether to configure the token or SSH key with the local git config", default true), <https://github.com/actions/checkout/blob/v7.0.1/action.yml>.
  - The cargo-deny book, common options: `--locked` "Asserts that the exact same dependencies and versions are used as when the existing Cargo.lock file was originally generated", given before the subcommand, <https://embarkstudios.github.io/cargo-deny/cli/common.html> (through Context7, `/websites/embarkstudios_github_io_cargo-deny`); `cargo deny --help`, cargo-deny 0.22.1.
  - cargo fmt: its help (rustfmt 1.10.0), which has no `--locked`; its source, `src/cargo-fmt/main.rs` on rustfmt's `master`, whose `get_cargo_metadata` runs `cargo metadata` with `no_deps()`, <https://github.com/rust-lang/rustfmt/blob/master/src/cargo-fmt/main.rs>; `cargo metadata --help` (cargo 1.99.1): `--no-deps`, "Output information only about the workspace members and don't fetch dependencies"; `cargo clippy --help`, `cargo test --help` and `cargo run --help`: `--locked`.
  - rustix 1.1.6, `process::getuid`, as Cargo fetched it (the tests' own user ID).
- **Read on 2026-12-15 (Sub-phase 9):**
  - MITRE CWE-778, Insufficient Logging: "When a security-critical event occurs, the product either does not record the event or omits important details about the event when logging it", <https://cwe.mitre.org/data/definitions/778.html>.
  - pipe(2), Errors: `EMFILE`, "The per-process limit on the number of open file descriptors has been reached"; `ENFILE`, "The system-wide limit on the total number of open files has been reached", and "The user hard limit on memory that can be allocated for pipes has been reached", <https://man7.org/linux/man-pages/man2/pipe.2.html>.
  - pipe(7), `/proc/sys/fs/pipe-user-pages-hard`: "When the value of this limit is zero (which is the default), no hard limit is applied"; `pipe-user-pages-soft`: while a user is at it, "individual pipes created by a user will be limited to two pages", default 16384, <https://man7.org/linux/man-pages/man7/pipe.7.html>.
  - pthread_create(3), Errors: `EAGAIN`, "Insufficient resources to create another thread", or a system-imposed limit on the number of threads (`RLIMIT_NPROC`, `threads-max`, `pid_max`), <https://man7.org/linux/man-pages/man3/pthread_create.3.html>. The three manual pages are man-pages 6.20, as man7.org serves them.
- **Read on 2026-12-16 (sign-off):**
  - GitHub's REST API, through `gh api`: for `jdx/mise-action` and `actions/checkout`, `releases`, `releases/latest`, `releases/tags/<tag>` (the notes of v5.4.0, v5.5.0, v5.6.0, v5.6.1 and v5.6.2, <https://github.com/jdx/mise-action/releases>), `git/ref/tags/<tag>`, `compare/<base>...<head>`, `commits/<sha>` and `commits/<sha>/check-runs`; for `jdx/mise`, `releases`, <https://github.com/jdx/mise/releases>; for this repository, `actions/caches`, and the logs of CI's runs of 2026-11-17 and 2026-11-25 (`gh run view --log`).
  - `git ls-remote` of <https://github.com/jdx/mise-action> and <https://github.com/actions/checkout>: their tags.
  - mise-action's `action.yml` at `924e7c5` (v5.3.0) and at `409a785` (v5.6.2), <https://github.com/jdx/mise-action/blob/409a78585f16b1cb5a75497118d8054c35839b01/action.yml>; at `409a785`, `src/env-export.ts`, `src/download-tool.ts`, `src/release-index.ts`, `src/min-version.ts`, `src/mise-path.ts`, `src/github-token.ts`, `src/packslip.ts`, parts of `src/index.ts`, and `.github/workflows/test.yml` (its `check-dist` job); at `924e7c5`, `src/index.ts`'s environment export.
  - mise's release index, which the action reads when `version` is unset, <https://mise.jdx.dev/releases.tsv>.
  - GitHub Docs, Secure use reference: "Using third-party actions" ("Pin actions to a full-length commit SHA … When selecting a SHA, you should verify it is from the action's repository and not a repository fork"; "always audit the source code of the action"; the lockfile as "the strongest protection available"), the least privilege of `GITHUB_TOKEN`, and GitHub-hosted runners as "ephemeral and clean isolated virtual machines", <https://docs.github.com/en/actions/reference/security/secure-use>.
  - GitHub Docs, Workflow syntax, `permissions`: "If you specify the access for any of these permissions, all of those that are not specified are set to `none`", <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax>.
  - GitHub Docs, Workflow dependency lockfiles, <https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles>.
  - zizmor's audit rules, `impostor-commit`, <https://docs.zizmor.sh/audits/#impostor-commit>.
  - curl(1), the installed manual page, published at <https://curl.se/docs/manpage.html>: the options v5.6.2 passes.
- **Unverified:** whether dbus-broker ever ends a method call that gets no reply; whether polkit can accept a check and never answer (as in the architecture review); that a caller not reading its replies never holds the service (reasoned from the bus's design, not tested).

## Appendix A: Entry points, Phase 12 update (draft, for Q3)

**Applied (Sub-phase 9, 2026-12-07):** in `3530e36`, as "Phase 12 update (2026-12-07)" in `project-overview.review.md`, after its Phase 11a update, approved by the owner on 2026-12-04 (plan D14, Q3). Before it went in, it was brought up to the end of the phase, each change read in the code with its tests: polkit's 5 s limit, which replaces this draft's "keep only themselves waiting (SEC-14)"; the D-Bus side under the watchdog and the exit with status 1 on a lost bus, no longer a panic; one journal line a minute for each refused user (Q5); the watchers' refusal of a caller whose user the bus doesn't give, and the call without a sender; the dev interface's own refusals; the uninstall's and the teardown's reset of the cooler's node (Q9), with this review's judgment of it; the theme reader as Omarchy's shell reads `shell.toml`, with its forms, references and limits (D58, D66, D67, D70 to D73); D75's refusal words; the app's announcements (CRV-11) and the client's replay (CRV-03), which refuses nothing; the guard's link, removal and documentation checks (CRV-01, CRV-02, Q8); and CI (Q7). The draft below stays as it was, for the record.

Ready to add under "Entry points after the cross-check (2026-10-27)" in `project-overview.review.md`, after its "Phase 11a update", once the owner agrees. Like that update, it reports and leaves the table's rows as decided.

> ## Phase 12 update (2026-11-25)
>
> What each entry point refuses as built at the end of Phase 12's security review (Sub-phase 3), for AGENTS.md rule 5. Where a row of the table above says otherwise, this update holds.
>
> - **The service's D-Bus methods** (20 on the main interface): polkit is asked before anything else, `AttachAudio()` included (security review SEC-03), so a caller it refuses gets `NotAuthorized` from every method and learns nothing of the state. Then: an argument outside the service's own lists or over 64 bytes → `InvalidArgument`, and no path built from it; a mode whose metrics can't be read → `ModeUnavailable`; a ninth watcher of one user or a 33rd in all → `TooManyWatchers`; another caller's change during a dev test session → `Busy`; `AttachAudio()` outside a Music mode → `AudioNotWanted`, after polkit; a settings file that can't be written → `Failed`. The fan and pump setters and their 1024-byte device paths left with Phase 11a Task 4. Calls whose polkit checks never answer keep only themselves waiting (SEC-14). Tested in `crates/odc-service/tests/dbus/refusals.rs` (every method, from a refused caller, in a Music mode and outside one; held checks) and the other topic files there.
> - **The signals the service receives:** `NameOwnerChanged` only from the bus driver, `PrepareForSleep` only from logind's name owner; a look-alike from any other connection changes nothing. Tested in `tests/dbus/watchers.rs`.
> - **The dev interface** (with `--dev` only): unchanged. `OverrideReadings()` also refuses a metric given twice or missing, a name over 64 bytes, a denominator of 0 and an unknown reason; the overrides need the test session.
> - **`AttachAudio()` and the pipe:** polkit `feed-audio` first, then a Music mode; the pipe is the service's own, the caller gets its write end only; samples that aren't finite count as 0, others are clipped to ±1; 200 ms without samples is silence; the reader takes at most 64 KiB at a time.
> - **The service's files:** the settings file is refused when it is a link, not a plain file, over 64 KiB, not UTF-8, unparsable (nesting over 80 included), out of form (a mode outside the table, a rotation over 3, a GPU address not in canonical form, an unknown word) or another `version`: moved aside, the last three kept, and the defaults written; retired keys are dropped and unknown fields kept. The ranking file is refused when it is a link, not a plain file, over 64 KiB or not strictly version 1: logged and deleted, a link removed and never followed. The folder is 0700 whichever unit starts first (SEC-04). The check and the read are two steps (SEC-09).
> - **Readings:** impossible readings give dashes, never a wrong number or a stop: a negative value, a counter that goes back, and an energy counter above its own range (SEC-05). Every number from a reading to a digit is computed in 128-bit integers.
> - **`opendeepcool-boot`:** unchanged; since Phase 11a its two polkit actions, `start-at-boot-on` and `start-at-boot-off`, are picked by its path and its first argument.
> - **`odc-e2e dev-interface-root`** (development PC): unchanged; it runs the checkout's own binary as root, as the development setup does (SEC-11).
> - **The package's scripts and hook** (root): replaces the row above. `post_install` only prints how to turn OpenDeepCool on. `pre_remove` stops the service where systemd runs the root, removes the administrator's files under OpenDeepCool's names in `/etc` and, outside a chroot, `/run` (fixed paths only), and disables every link (`systemctl disable`, `--global`, and `--runtime` outside a chroot). `post_remove` gives the package zones' `energy_uj` back to root (never in a chroot), removes the state directory once the service has stopped, then the account and the group. The upgrade hook runs only systemd's `systemd-hook restart opendeepcool.service`. No script reads the dev manifest, and none reaches into users' sessions (owner, 2026-11-10). Tested by the package test (Phase 11 Task 5) and `crates/odc-service/tests/packaging/scriptlets.rs`.
> - **The settings app:** flags `--report` (alone, a user's own) and the tests' five; any other argument is refused. `--report` runs only `pacman -Q opendeepcool`, `systemctl show` with fixed properties, `journalctl` for the three units and `coredumpctl list`, reads `/etc/os-release` and the kernel's release, scrubs the home folder, machine ID, boot ID, host name and login name from what it prints, and sends nothing. Banners escape their text before it is shown as markup. The Start at boot rules stand.
> - **The audio helper:** unchanged; its only flag is `--target <node>`, for the tests; it ends when its program file is replaced or removed.
> - **The dev tool, `odc-dev`** (development PC): replaces "Dev scripts". `setup` refuses root, and refuses while the package is installed; only `install-root`, `test-access-root` and `remove-root` run as root, through pkexec, and each needs `PKEXEC_UID`; a manifest with an empty line, `/`, a `..` component, a relative path or a path outside the dev locations is refused. The root steps install the checkout's files as they are (SEC-11; P5-03, OV-17).
> - **The GPU-rank helper** (as `opendeepcool`): sysfs and the GPUs' DRM render nodes; a driver without a kind signal is never opened; an answer over 64 KiB, or an item length the kernel marks as an error, is refused; a failed query leaves the GPU unknown, with its error; its three flags are for the tests, and its unit passes none. Tested in `crates/odc-gpu-rank/tests/`.
> - **The commit guard** (development): a listed value in a file's text or name, in any line of a commit or tag message (comment lines included), in an identity or in a pushed ref's name; a local-only folder; a vendor file type; a file over 2 MiB; a binary file; DeepCreative's code markers outside Markdown; another identity than the no-reply address (SEC-02, SEC-06). Tested in `tools/guard/tests/hooks.rs`.
