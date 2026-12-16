# Phase 12, Sub-phase 5: the Arch Linux best practices review

**Specialist:** Subagent 6, Arch Linux, its official documentation, the Arch Wiki and platform-specific development practice
**Reviewed:** 2026-11-26, on branch `phase-12-deep-review`, from `913c0eb` (Sub-phase 5 started) to `c6fe535`
**Prefix of the findings:** ARL
**Inputs:** the [guideline](../final-deep-review-guideline.md), the [plan](../plans/phase-12-deep-review.plan.md) and its [solution review](../solution-reviews/phase-12-deep-review.review.md), the [tracking file](deep_review_tracking.md), the [architecture](architecture-review.md), [security](security-review.md) and [Rust](rust-review.md) reviews with their commits, `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Phases 11 to 13, System Footprint, Decisions Log), the [Arch portability review](../solution-reviews/arch-portability.review.md) and its outcomes, the Phase 11 plan and report, and every file under `packaging/`, `tools/dev/`, `.github/workflows/` and `mise.toml`, with the tests that read them.

## 1. Executive summary

OpenDeepCool's packaging is careful and close to Arch's guidelines. It is one package, built from a signed tag through git; `prepare()`, `build()` and `check()` are the Rust package guidelines' own; the programs users don't run live in `/usr/lib/opendeepcool/`; nothing is enabled at install; every unit is hardened and scored; every installed file is listed in `packaging/FILES.md`, and tests hold the PKGBUILD, the README and the files to that list. A rootless throwaway root proves the install, the upgrade and the uninstall.

I found no Critical or High issue. I found two Medium ones and twelve Low ones (ARL-01 to ARL-14):

- **Fixed, in seven commits:**
  - namcap's checks of a built package, which the PRD's packaging decision names, ran only once, by hand, in Phase 11. The package test now runs namcap on the package it builds, inside its root, as Arch's own clean-chroot builds do (ARL-01, Medium).
  - That gap had let one in: since Phase 11a the settings app links `libgraphene` directly, and the package didn't name `graphene` (ARL-03).
  - `check()` runs two programs that only other packages brought: `xmllint` and `setpriv` (ARL-04).
  - The launcher entry and the icon were the only installed files with no checker (ARL-05).
  - Stale text: the releases called Phase 12 (plan D6, ARL-06), FILES.md's old test path (ARL-07), a false comment in the removal script (ARL-08).
- **For the owner, two questions:**
  - the uninstall doesn't give the cooler's device node back: udev keeps a group that no rule sets, so the node keeps the deleted group's number, mode 0660, until the cooler is plugged in again or the PC restarts. The PRD, FILES.md and the README say the udev reload undoes it (ARL-02, Medium);
  - the Arch Wiki says package removal keeps a system account on purpose, while the PRD says Arch's guidelines are silent on it (ARL-09).
- **Judged and left, with the evidence:** the build flags, LTO and codegen units (ARL-10), shadow stacks (ARL-11), the systemd version the units need (ARL-12), the icon's format (ARL-13), and the dev copy's state directory mode (ARL-14).

Every password-free check passes. The workspace has 770 tests, against 765 after Sub-phase 4. The package test passed on the final commit, 27 of 27, namcap's new check included.

**Sub-phase 9 follow-up (2026-12-07).** The owner answered both questions "all as recommended" (plan D14, 2026-12-04), and both are done. The uninstall and `odc-dev teardown` give the cooler's node back to root before the group goes (ARL-02, `bc8672e` and `aaf801b`). The Decisions Log cites the Arch Wiki's note on keeping a removed package's account, with the mitigation (ARL-09, `7bab9cc`). I found two more issues, both in the package test, and fixed both:

- it left the packages pacman downloaded for its root in `/tmp`, hundreds of files and megabytes of memory a run (ARL-15, Medium, the orchestrator's outstanding issue 7, `a9ee8b3`);
- its root step trusted `pacstrap -N`'s exit status, which is 0 even when pacstrap fails (ARL-16, Low, `b2d5d00`). My first fix also read a package scriptlet's own error line, and failed a good root; the package test caught it, and `78cdac7` corrects it.

The workspace has 803 tests, against 795 at the start. The package test passed on the last commit that touches it, `78cdac7`, 27 of 27. No run of it left a new file in `/tmp`.

## 2. Review scope

- **The PKGBUILD and its files** (`packaging/arch/`): every variable and function against PKGBUILD(5), the PKGBUILD article, Arch's package guidelines and the Rust package guidelines; makepkg.conf's flags; the dependency lists; `.SRCINFO`; the `.install` scriptlets; the pacman hook (alpm-hooks(5)); the package sources' license. namcap on the PKGBUILD and on the package the Phase 11a sign-off exported to `target/candidate/`; shellcheck on the scriptlets.
- **The system files** (`packaging/`): the three units (systemd.unit(5), systemd.service(5), systemd.exec(5)), checked with `systemd-analyze verify` and `security --offline=true`; sysusers.d(5); the udev rules (udev(7), `udevadm verify`); the polkit policy and the D-Bus policy and their folders; the launcher entry (`desktop-file-validate`) and the icon; the file hierarchy and the licenses.
- **Install, upgrade and uninstall:** what each pacman step, scriptlet and hook does, in order; `FILES.md` against the PKGBUILD and the README.
- **Portability** across Arch-based systemd distributions (AGENTS.md rule 14 and the portability review).
- **The development tooling's Arch side:** `odc-dev`'s root steps and `tools/dev/` (drop-ins, reconnect rule), CI's Arch container, `mise.toml` (unchanged, plan D8).
- **The leads** from Sub-phases 3 and 4: SEC-04 (directory modes), SEC-13 (the release key), the sandboxes, RST-01 and RST-02 (the journal's prefixes, the start), the release build's flags, RST-03 (CI and `--all-features`), RST-07 (the smaller lock file). And plan D6's renumbering.

Out of scope, and left to the specialists after me: code structure (Sub-phase 6), the app's look (7), and the independent code review (8). The units' hardening was the security review's; I changed none of it.

## 3. Current implementation assessment

### The PKGBUILD

| Item | Assessment |
|---|---|
| `pkgname`, `pkgver`, `pkgrel`, `pkgdesc`, `url` | One lowercase name; `0.1.0`, the plain `major.minor.patch` the owner chose; a description of 61 characters without the package's name; HTTPS. Lines at most 100 characters |
| `arch=('x86_64')` | The AUR's required architecture; the GPU helper's kernel structures are generated for it (PRD, GPU kernel structures) |
| `license=('MIT')` | An SPDX identifier, and MIT's text installed in `/usr/share/licenses/opendeepcool/`, as the PKGBUILD article asks of license families |
| `depends` | The libraries the programs link and the programs and data they use. One library was missing (ARL-03, fixed) |
| `makedepends=('cargo' 'git')` | As the Rust guidelines ask (`cargo`) and the VCS rule (`git`); `pkgconf`, which the GTK crates' build scripts call, is in base-devel |
| `checkdepends` | Missing (ARL-04, fixed) |
| `optdepends` | `nvidia-utils`, the package with NVML and CUDA |
| `options=('!debug')` | The owner's (2026-11-16): one package, so `pacman -R` removes everything |
| `install`, `source`, `validpgpkeys`, `sha256sums` | The scriptlets' file; `git+https://…?signed#tag=v$pkgver`; the key and the checksum wait for Phase 13 (SEC-13, below) |
| `backup` | None, rightly: the package ships nothing in `/etc` |
| `prepare()` | `RUSTUP_TOOLCHAIN=stable` and `cargo fetch --locked --target host-tuple`, word for word the Rust guidelines' |
| `build()` | `--frozen --release`, `CARGO_TARGET_DIR=target`, and only the five crates whose programs ship (ARC-01's test keeps test code out). Not `--all-features`: the one feature only adds the app's display tests |
| `check()` | `--frozen --workspace`, as the guidelines ask of a workspace, without the three crates that need a cooler, a display or a throwaway root; not `--release`, as the guidelines advise |
| `package()` | Only `install -Dm` lines, each file with its mode, tested against FILES.md; the one local variable is `_id`, underscore-prefixed as the package guidelines ask |
| `.SRCINFO` | What `makepkg --printsrcinfo` writes, checked by a test |
| `LICENSE` | Arch's 0BSD text for package sources, word for word (AUR submission guidelines; RFC 40) |

namcap on the PKGBUILD prints nothing (with `-i`, one note: no `Contributor` line, which the AUR guidelines ask only for earlier maintainers). shellcheck, run as the Arch tools test frames the PKGBUILD, finds nothing.

### makepkg.conf's flags and the release profile

This was the Rust review's lead. makepkg exports `CFLAGS`, `CXXFLAGS` and `LDFLAGS` from `/etc/makepkg.conf`, and with the default `lto` option appends `LTOFLAGS` (`-flto=auto`) to the three; that is all `lto` does (makepkg.conf(5); `/usr/share/makepkg/buildenv/lto.sh`, pacman 7.1.0). None of them reaches this build: the lock file has no `cc` crate, so no C or C++ is compiled, and rustc doesn't read `LDFLAGS`. `RUSTFLAGS="-C force-frame-pointers=yes"` from `/etc/makepkg.conf.d/rust.conf` does apply, which keeps Arch's frame pointers for profiling. `DEBUG_RUSTFLAGS` applies only with the `debug` option (`buildenv/rust.sh`), which the PKGBUILD turns off. makepkg strips the programs (`--strip-all`).

The result, read with `readelf` on the five programs of the Phase 11a sign-off package: full RELRO (`GNU_RELRO` with `BIND_NOW`), PIE, a non-executable stack, no RPATH or RUNPATH: everything Arch's security guidelines ask of a binary. The release profile keeps Cargo's defaults for `lto` (thin local LTO) and `codegen-units` (16); the owner's `panic = "abort"` and `overflow-checks = true` stay (ARL-10).

### The scriptlets and the hook

- `post_install` only prints how to turn OpenDeepCool on, as Arch's guidelines ask of an important message; `optdepends` is left to pacman, which prints it.
- `pre_remove` stops the service where systemd runs the root, removes an administrator's files under OpenDeepCool's names, then every link. `post_remove` gives the power counters back to root outside a chroot, removes the state folder, then the account and the group. Every expansion is quoted, the functions and variables are prefixed `_odc_`, and the script doesn't end with `exit` (the PKGBUILD article's note). shellcheck finds nothing; with every optional check (`-o all`) it suggests only braces around variables and a default `case` branch, style that doesn't change what runs.
- No `pre_upgrade` or `post_upgrade`, rightly: on an upgrade pacman runs neither removal function, and systemd's hooks do the rest (below).
- The hook `opendeepcool-restart.hook` runs systemd's own `systemd-hook restart`, which is `systemctl try-restart` and skips a chroot or a root that isn't booted. Its name sorts after systemd's numbered hooks and `dbus-reload.hook` (alpm-hooks(5): "Hooks are run in alphabetical order of their file name"), so the new unit, rule and policy are loaded first. openssh, its model, now also marks `sshd` in a `PreTransaction` hook (`Markers=needs-restart`) for systemd's `35-systemd-enqueue-marked.hook`, and keeps its restart hook; OpenDeepCool's one hook does the restart that matters.

One comment was false (ARL-08, fixed).

### The units

`systemd-analyze verify` accepts both system units in a scratch root, and the tests check the user unit. `systemd-analyze security --offline=true` (systemd 262) scores them 0.4, 0.4 and 0.6, as Sub-phase 3 left them, and each setting left open has its reason in the unit (the security review lists them). Arch's security guidelines name `PrivateTmp`, `ProtectSystem=strict`, `ProtectHome`, `PrivateDevices`, `ProtectKernelTunables`, `ProtectControlGroups`, `NoNewPrivileges`, `MemoryDenyWriteExecute`, `LockPersonality`, `SystemCallFilter=@system-service`, `SystemCallArchitectures=native`, `PrivateNetwork`, `RestrictAddressFamilies`, `IPAddressDeny` and `ProtectHostname`: every unit has each one or the reason it can't (`DevicePolicy=closed` with named devices for the two that need devices). I found nothing in Arch's or systemd's documentation that justifies a change.

- **Directories (SEC-04's lead):** only the two system units name a directory, both `StateDirectory=opendeepcool` with `StateDirectoryMode=0700` and `UMask=0077`; no unit has a runtime, cache, logs or configuration directory. systemd.exec(5) sets the innermost directory's mode at each start and owns it by `User=` and `Group=`; the GPU-rank unit has no `Group=`, so it gets the account's own group, the same as the service's. FILES.md and the README say `opendeepcool:opendeepcool 0700`. All agree. The dev copy's drop-ins are ARL-14.
- **The journal (RST-01's lead):** `SyslogLevelPrefix=` defaults to true and no unit sets it, nor `StandardOutput=` or `StandardError=`; a system unit's output goes to the journal by default (`DefaultStandardOutput=journal`, `DefaultStandardError=inherit`, systemd-system.conf(5)). So journald reads the `<N>` prefix of every line, as RST-01 needs.
- **The start (RST-02's lead):** `Type=notify` with `NotifyAccess=main`; no `TimeoutStartSec=`, so the manager's 90 s default applies (systemd.service(5), systemd-system.conf(5)); `WatchdogSec=15`. A `READY=1` that never arrives ends in the start timeout, as RST-02 describes. The GPU-rank one-shot sets `TimeoutStartSec=30`, since a one-shot has none by default.
- **Supervision:** `Restart=on-failure` with `RestartSteps=` and `RestartMaxDelaySec=` (systemd 254 and later) and no start limit, the owner's design (OV-03).
- **The GPU-rank unit's `[Install] WantedBy=opendeepcool.service`** repeats the service's own `Wants=`; harmless, and a Phase 6 test pins it.
- **The sound helper's user unit:** `ConditionUser=!@system`, `WantedBy=default.target` for `systemctl --global enable`; it ends with a failure when its program is replaced, so `Restart=on-failure` starts the new one after an upgrade.

### sysusers, udev, D-Bus and polkit

- **sysusers.d:** `u! opendeepcool - "OpenDeepCool display service"`: a fully locked system account and its group, the form sysusers.d(5) recommends ("This is recommended, since logins should typically not be allowed for system users"), available since systemd 257 (ARL-12). Arch's to-do list moves packages to it too.
- **udev:** `70-opendeepcool.rules` in `/usr/lib/udev/rules.d/`, where packages put rules (the Arch Wiki, udev); `udevadm verify` passes. The hidraw line sets `GROUP` and `MODE` for the cooler only; the powercap line gives the group read of the package zones' `energy_uj` through `RUN` with full paths and `%p`. On install, systemd's hooks run in the right order: `20-systemd-sysusers` makes the group before `35-systemd-udev-reload` loads the rule and triggers a change. What the uninstall can't take back is ARL-02.
- **D-Bus:** the policy is in `/usr/share/dbus-1/system.d/`, which dbus-daemon(1) reserves for packages ("Third-party packages should install the default policies … into that directory"), and dbus-broker reads it too. `dbus-reload.hook` reloads the bus after sysusers made the account.
- **polkit:** the actions are in `/usr/share/polkit-1/actions/` (the Arch Wiki, polkit), validated against polkit's DTD by a test.

### The launcher entry and the icon

`io.github.dtmarangoni.OpenDeepCool.desktop` is a reverse-DNS desktop file ID, as the Desktop Entry Specification recommends, and the app's GTK application ID is the same. `desktop-file-validate` (desktop-file-utils 0.28) prints nothing: no error and no hint; `Settings` is a registered main category and `HardwareSettings` its additional one. The icon is a scalable SVG in hicolor's `scalable/apps`, whose folders `hicolor-icon-theme` owns, a dependency. Neither file had a test (ARL-05, fixed); the icon has no PNG (ARL-13).

### The file hierarchy and the licenses

The programs follow the UAPI.9 Linux File System Hierarchy, which file-hierarchy(7) points to: `/usr/lib/<package>/` holds "private static vendor resources of the package, including private binaries", and `/var/lib/<package>/` its "persistent private data", made with `StateDirectory=`. Arch's guidelines say the same, and to avoid `/usr/libexec` and `/usr/local`. Nothing is installed in `/etc`. The program's MIT license is in `/usr/share/licenses/opendeepcool/`; the package sources' 0BSD license is for the AUR copy and isn't installed.

### Install, upgrade and uninstall

- **Install:** pacman extracts the files; `post_install` prints the commands; then, in order, `20-systemd-sysusers` makes the account, `30-systemd-daemon-reload-system` and `-user` load the units, `35-systemd-udev-reload` loads the rule and triggers a change, `dbus-reload` reloads the bus. Nothing is enabled or started, as Arch's packages don't ("By default, Arch Linux does not make use of systemd presets, and does not enable most services on installation", the Arch Wiki, systemd). The package test finds no link to an OpenDeepCool unit after the install.
- **Upgrade:** the same hooks, then `opendeepcool-restart.hook` restarts a running service on the new program. Path triggers count a reinstall or a downgrade as an upgrade too (alpm-hooks(5)). The account is kept: sysusers only creates what is missing. The sound helper restarts itself.
- **Uninstall:** `pre_remove` and `post_remove` as above, then systemd's hooks unload the units, the rule and the policy. The package test installs and removes the package both ways in a throwaway root and requires the root to end as it started; it can't see udev or the host's devices, which a chroot doesn't run (ARL-02).
- **The lists:** tests require `package()` to install exactly FILES.md's first table and the README to list exactly FILES.md's paths; the package test finds each path with its owner and mode.

### Portability

Nothing under `packaging/`, in CI or in the dev drop-ins names Omarchy, a desktop or a window manager (searched). The package needs systemd, as the portability review decided (AP-04), and the units need systemd 257 for `u!` (ARL-12). The D-Bus policy works with dbus-daemon and dbus-broker alike.

### The development tooling and CI

- **`odc-dev`:** its root steps start only full-path system tools (`systemd-sysusers`, `udevadm`, `gpasswd`, `getent`, `systemctl`, `busctl`, `pacman`), install into `/etc` and `/usr/local`, where an administrator's own copy belongs, reload udev, polkit, the bus and the units, and retrigger the cooler and the power zones. `tools/dev/reconnect.rules` passes `udevadm verify`. Its teardown relies on the trigger for the hidraw node, as the package does (ARL-02).
- **CI:** every job runs in `archlinux:base-devel` with a full upgrade first. RST-03's lead: `--all-features` adds only `odc-app`'s `weston-tests` feature, which has no dependency of its own (`crates/odc-app/Cargo.toml:13–16`), so the eight test targets need nothing beyond what `cargo test --workspace` already compiles with `gtk4`, which brings graphene, pango, cairo, glib2 and their pkg-config files; `pkgconf` is in base-devel. Only the sign-off's CI run proves it.
- **RST-07's lead:** the package test on `c6fe535` fetched and built from the 213-package lock file.
- **SEC-13:** `validpgpkeys=()` and `sha256sums=('SKIP')` stay until Phase 13's first release, which must fill both; makepkg fails closed on an untrusted signature until then. Left as the brief asks.
- **`mise.toml`:** unchanged (plan D8).

## 4. Identified issues and weaknesses

1. namcap never checked a built package automatically (ARL-01).
2. The uninstall leaves the cooler's device node with the deleted group's number (ARL-02).
3. The package didn't name `graphene`, which the settings app links (ARL-03).
4. `check()` needed two programs that only other packages brought (ARL-04).
5. The launcher entry and the icon had no checker (ARL-05).
6. Stale text: Phase 12 for the releases (ARL-06), FILES.md's test path (ARL-07), the removal script's `-q` comment (ARL-08).
7. The PRD's premise for deleting the account (ARL-09).
8. Judged and left: build flags (ARL-10), shadow stacks (ARL-11), the systemd version (ARL-12), the icon's format (ARL-13), the dev drop-ins' directory mode (ARL-14).

## 5. Findings by severity

### Critical

None.

### High

None.

### Medium

#### ARL-01: namcap never checked a built package automatically

- **Evidence:** the PRD's Decisions Log, "Packaging guidelines", names "namcap's binary checks" (`docs/prp/prds/opendeepcool-lp360.prd.md:653`), and its Technical Approach says "namcap's binary checks pass" (`:244`). Phase 11's acceptance criterion AC4 asked for no namcap error "on every binary" (`docs/prp/plans/phase-11-packaging-final-validation.plan.md:800`), and its report ran namcap on the built package once, by hand (`docs/prp/reports/phase-11-packaging-final-validation.report.md:84–93`). Since then only `namcap PKGBUILD` ran, in the Arch tools test (`crates/odc-e2e/tests/arch_tools.rs:113–126` at `913c0eb`); the package test built the package twice without looking at it with namcap. The Arch Wiki's namcap page: it "can analyze both the PKGBUILD file and the resulting package tarball", and Arch's own clean-chroot builder offers it for the package ("`-n` Run namcap on the build package", makechrootpkg(1)).
- **Effect:** a package defect namcap reports could reach a release unnoticed, and one did: ARL-03 entered in Phase 11a. The binary checks the owner chose (full RELRO, PIE, no executable stack, no text relocations, no RPATH) held only by chance of the toolchain.
- **Recommendation:** run namcap on the built package in the package test, and fail on anything that isn't explained.
- **Done:** fixed in `ceaed86`. The package test installs `namcap` in its root and runs `namcap -m` on the AUR way's package as the build user there, right after the build, as `makechrootpkg -n` does in a clean chroot. It fails on any error, on any line it can't read (namcap exits 0 whatever it finds, and prints an unreadable package as a plain `Error:` line), and on any warning but two explained kinds: `unused-sodepend` for the dynamic loader, which every Rust program names without a symbol (Phase 11's report), and `dependency-not-needed` for the five dependencies the package uses without linking a library (`dbus`, `hwdata`, `pipewire-audio`, `polkit`, `systemd`, the PKGBUILD's `depends` comment). Unit tests hold namcap's verbatim output on the Phase 11a sign-off package, which fails on graphene, the same output with graphene named, which passes, and nine kinds of finding that must fail; another keeps the explained list within the package's `depends`. AGENTS.md's description of `--only package` says so. On `c6fe535` the check passed: "no error, and 10 warnings, each explained".

#### ARL-02: The uninstall leaves the cooler's device node with the deleted group's number

- **Evidence:**
  - The rule sets the cooler's hidraw node to group `opendeepcool`, mode 0660 (`packaging/udev/70-opendeepcool.rules:3`).
  - The documents say the uninstall undoes it through udev: FILES.md, "Removed by: systemd's `35-systemd-udev-reload.hook` reloads udev and triggers a change once the rule is gone" (`packaging/FILES.md:65`); the PRD's System Footprint, "systemd's pacman hook reloads udev, so the access ends at once" (`opendeepcool-lp360.prd.md:584`); the README, "the uninstall puts both back".
  - That hook runs `udevadm control --reload`, then `udevadm trigger -c change` (`/usr/share/libalpm/scripts/systemd-hook`, systemd 262; skipped altogether when `/etc/systemd/do-not-udevadm-trigger-on-update` exists).
  - On a change event udev sets a node's group only when a rule or the kernel names one. systemd's source on `main`, read 2026-11-26: `update_devnode()` (`src/udev/udev-event.c`) fills a group no rule set from the kernel's `DEVGID` alone, and `udev_node_apply_permissions_impl()` (`src/udev/udev-node.c`) applies it only when it is valid (`apply_gid = gid_is_valid(gid) && stats.st_gid != gid`); otherwise it logs "Preserve permissions". The mode is handled the same way.
  - The kernel names no group or mode for a hidraw node: on this PC the cooler's node's `uevent` holds only `MAJOR`, `MINOR` and `DEVNAME`. No rule of systemd 262 in `/usr/lib/udev/rules.d/` sets a group for hidraw nodes.
  - The package already knows this for sysfs attributes: `post_remove` gives the power counters back itself, "which a udev reload can't undo" (FILES.md), and `odc-dev teardown` resets the USB `authorized` switch the same way ("A re-trigger can't take back the reconnect rule's chgrp and chmod", `tools/dev/src/install.rs:217`). For the hidraw node both rely on the trigger (`retrigger()`, `tools/dev/src/install.rs:307`).
- **Effect:** after `pacman -R opendeepcool`, the cooler's node stays `root:<the old group's number>` with mode 0660 until the kernel makes a new node: when the cooler is plugged in again or the PC restarts. Processes that still hold that group, such as the owner's session after `odc-dev setup --test-access`, can still write to the display, and a group created later with the same number gets the same access. Writing to the cooler only changes its picture, so the risk is small; but rule 7 promises that the uninstall removes every permission it made, and three documents say this one goes at once.
- **Not verified end to end:** no real uninstall ran (a system change). The package test runs in a chroot, where no udev runs and the host's devices aren't touched, so it can't show this. The evidence is udev's source and the kernel's `uevent` on this PC.
- **Recommendation:** in `post_remove`, outside a chroot and before the account goes, give each hidraw node of the cooler (`3633:000c`) whose group is still `opendeepcool` back to root and take the group's read and write away: the kernel's own `root:root 0600`, the state before the install, as `_odc_power_counters` does for the counters. Only a node whose group is still OpenDeepCool's is touched, so an administrator's own rule for the cooler stays. Do the same in `odc-dev teardown`. Test it with a scriptlet test over a fake device tree, and check it at the next real uninstall (Phase 13's fresh install before the beta) with `stat` on the node. Alternatively, keep the behaviour and say in the three documents that the node keeps the number until the cooler is plugged in again or the PC restarts.
- **Done:** not changed. It changes what the uninstall does, which the owner specified (rule 7; PRD, Uninstall), and the proof the brief asks for, a test that fails first, needs a real uninstall. A question for the owner (section 10).
- **Done (Sub-phase 9, 2026-12-07):** fixed in `bc8672e` (the uninstall) and `aaf801b` (`odc-dev teardown`), as the owner answered: "all as recommended" (plan D14, Q9, 2026-12-04).
  - **The uninstall:** `post_remove` gives each of the cooler's hidraw nodes whose group is still `opendeepcool` back to the kernel's `root:root 0600`. It does so after the power counters and before the state folder, the account and the group go, and never in a chroot, as `_odc_power_counters` does.
    - It finds the nodes as the udev rule does: each `/sys/class/hidraw/hidrawN` whose device, or a parent of it, has `idVendor` 3633 and `idProduct` 000c on the same device (udev(7), `ATTRS`). The node is `/dev/hidrawN` by that name, never found by an index.
    - A node that an administrator's own rule gave another group stays as it is.
  - **The teardown:** `odc-dev teardown` does the same before its manifest's removals, comparing each node's group number with the group's, read before the group goes. It does so only when its manifest lists the group, the dev setup's own. The test access (`setup --test-access`) leaves the nodes: there the group is the package's, and it stays.
  - **Tests:** a scriptlet test runs `post_remove` over a fake device tree, with the system's commands stubbed (`crates/odc-service/tests/packaging/scriptlets.rs`). The tree holds seven nodes:
    - two of the cooler's in the group, one of them behind a hub;
    - one of the cooler's in an administrator's group;
    - one of the cooler's whose node is gone;
    - another product of the same vendor, the same product number from another vendor, and another device.

    Outside a chroot, the removal resets exactly the two, after the counters and before `rm`, `userdel` and `groupdel`; in a chroot it touches no device. `odc-dev`'s own test checks the same cases, plus a group with another number, a missing group and the test access's manifest. The test kit now lays a USB HID node out as the kernel does (`FakeTree::usb_hid`), and `odc-device`'s own lookup finds the cooler in it. Before each change, its test failed: the removal gave back only the counters before the folder, the account and the group went, and the teardown found no node to reset.
  - **Documents:** the PRD's System Footprint (the udev rule's row and the dev rule's), `packaging/FILES.md` and the README now say what happens. udev keeps a node's group and mode once no rule sets them, so the removal gives the node back itself.
  - **Evidence, read again today** rather than taken from the first reading:
    - systemd's `update_devnode()` and `udev_node_apply_permissions_impl()` on `main`, as quoted above (`apply_gid = gid_is_valid(gid) && stats.st_gid != gid`; otherwise "Preserve permissions");
    - the kernel's `devtmpfs_create_node()`, which gives a node root's user and group, and mode 0600 when its class names none; the hidraw class names only itself (`drivers/base/devtmpfs.c`, `drivers/hid/hidraw.c`, on `master`).
  - **Deferred:** a real uninstall checks it in Phase 13, at the fresh install before the beta (`stat` on the node after `pacman -R`). A real `odc-dev teardown` waits for a PC with the dev setup installed. Both are system changes, not run here.

#### ARL-15: The package test left pacman's downloads in `/tmp` (Sub-phase 9, 2026-12-07)

- **Evidence:** the orchestrator's outstanding issue 7 (2026-12-04).
  - After one package test, `/tmp` held 436 more files: 218 packages and their signatures, 255 MB of the PC's memory, since `/tmp` is a tmpfs. All were written while `pacstrap -N -c` built the root.
  - A second run left 538 more (482 MB).
  - It has happened since Phase 11 Task 5, while AGENTS.md says the test "changes nothing on the PC".
- **The cause, read today in pacman's source** (`lib/libalpm/util.c`, `_alpm_filecache_setup()`):
  - libalpm downloads into the first cache folder in its list that exists, or can be made, and that it can write.
  - When there is none, it adds `/tmp` and warns "couldn't find or create package cache, using %s instead". Its `TMPDIR` branch takes that folder only when `stat()` fails, so it is always `/tmp`.
  - With `-c`, pacstrap gives pacman no `--cachedir`, so the list is the host configuration's (`/usr/bin/pacstrap`, arch-install-scripts 31): the host's cache. That cache belongs to root, whom the user namespace doesn't map, so pacman can't write it.
- **Fix:** `a9ee8b3`.
  - The test writes its own pacman configuration beside the root, and pacstrap gets it with `-C`. It is an `[options]` section listing a cache of the run's own (`<work>/cache/`) first and the host's cache folders next, as `pacman-conf CacheDir` names them, then the host's configuration as it is.
  - pacman.conf(5): cache folders "are tried in the order they are listed in the config file", and a package found in none "will be downloaded to the first cache directory with write access". So pacman reads what the host has already, and downloads the rest into the run's cache, even where the host's would be writable.
  - pacman adds each `CacheDir` line to its list, and takes its default only when none is listed (`src/pacman/conf.c`). The unit test below shows that a second `[options]` section is read with the first.
  - Before pacstrap runs, `pacman-conf` must read the run's cache first from the file. After it, the step fails on libalpm's warning.
  - The cleanup removes the cache with the root, and a killed run's goes at the next run's start, as its root does.
  - pacman splits a `CacheDir` value at spaces, so a work folder whose path has a blank is refused.
  - The root step's note counts the packages downloaded into the run's cache.
- **Tests:** a unit test writes such a configuration around a made-up host's, which lists a cache of its own, and has `pacman-conf` read it back: the run's cache, the host's default, the host's own, in that order. Another refuses a cache path with a space, a tab or a newline.
- **Proof:** the package test on `a9ee8b3` passed, 27 of 27. Its root step downloaded 269 of the root's 331 packages into the run's own cache. `/tmp` held no package file before or after the run (0 and 0), and no new entry at all: only two of the desktop session's own were gone. The runs on `b2d5d00` (section 9) and `78cdac7` left no new entry either, and the one on `78cdac7` again downloaded 269 packages into its own cache.

### Low

#### ARL-03: The package didn't name `graphene`, a library the settings app links

- **Evidence:** in the Phase 11a sign-off package (`target/candidate/opendeepcool-0.1.0-2-x86_64.pkg.tar.zst`), `readelf -d usr/bin/opendeepcool` lists `NEEDED libgraphene-1.0.so.0`, and `nm -D` shows the app imports `graphene_rect_get_height`. The app reads widget bounds with `compute_bounds()`, which returns a graphene rectangle (`crates/odc-app/src/ui/window.rs:835`, `crates/odc-app/src/ui/window/probes.rs:93`), since Phase 11a Task 7 (`570ee26`, 2026-11-19). `pacman -Qo` gives the library to `graphene`, which `gtk4` depends on. namcap on that package: `W: dependency-implicitly-satisfied graphene`. The PKGBUILD's `depends` didn't list it.
- **Rule:** Arch's package guidelines: "Do not rely on transitive dependencies … as they might break, if one of the dependencies is updated" and "List all direct library dependencies". The PKGBUILD article: "The depends array should list all direct first level dependencies even when some are already declared transitively."
- **Effect:** none today, since gtk4 brings graphene; a gtk4 that stopped depending on it would leave the app unable to start. Phase 11's namcap result no longer held.
- **Done:** fixed in `caf3e9b`: `graphene` in `depends`, `.SRCINFO` regenerated. namcap on the package built from `c6fe535` no longer warns about it.

#### ARL-04: `check()` needed two programs that only other packages brought

- **Evidence:** `check()` runs the workspace's tests (`packaging/arch/PKGBUILD:61–68` at `913c0eb`). Two of them start programs outside `depends`: `xmllint` (libxml2) checks the D-Bus and polkit files (`crates/odc-service/tests/packaging/policy.rs:10`, `unit.rs:133–143`), and `setpriv` (util-linux) starts the test kit's accessibility bus (`crates/odc-testkit/src/bus.rs:134–138`) in `the_accessibility_bus_holds_the_registry_and_takes_it_along` (`crates/odc-testkit/tests/fake_service.rs:263`), which runs wherever at-spi2-core is installed, as gtk4 brings it. Neither package is a direct dependency of base-devel (`pacman -Si base-devel`); they arrived through fakeroot, gettext and pacman's libarchive.
- **Rule:** the PKGBUILD article: `checkdepends` lists "packages that the software depends on to run its test suite", and base-devel's own dependencies "should not be included", which its tip checks with `pactree -rsud1`, the direct ones. Arch's clean chroot holds only base-devel ("mkarchroot <chrootdir>/root base-devel", makechrootpkg(1)).
- **Done:** fixed in `0b2327a`: `checkdepends=('libxml2' 'util-linux')` with its reason, `.SRCINFO` regenerated; the package test's root installs `checkdepends` with the other dependencies before its first snapshot; the PKGBUILD test pins the list and its reason; the Arch tools test's shellcheck framing marks the new array as used (shellcheck reported `SC2034` without it). `bash`, which one test starts, isn't listed: makepkg itself runs on bash, and every PKGBUILD is a Bash script.

#### ARL-05: The launcher entry and the icon had no checker

- **Evidence:** every other installed file has one in the tests: `systemd-analyze` for the units, `udevadm verify` for the rules, `xmllint` for the D-Bus and polkit files, namcap and shellcheck for the PKGBUILD and the scriptlets. `packaging/applications/…desktop` and `packaging/icons/…svg` had none. `desktop-file-validate` passes today with no output; on a copy without the main category it exits 0 and prints two hints, so a test must read its output, not only its status.
- **Done:** fixed in `c6fe535`: the Arch tools test runs `desktop-file-validate` on the entry and requires no output at all, and checks with `xmllint` that the icon is well-formed XML whose root is `<svg>`; a broken SVG made `xmllint` fail. CI's test job names `desktop-file-utils`, which it had only through gtk4; the sign-off's CI run proves it.

#### ARL-06: The PKGBUILD and FILES.md called the releases Phase 12

- **Evidence:** `packaging/arch/PKGBUILD:5` and `:42`, `packaging/FILES.md:36` at `913c0eb`. Plan D6 gives them to this review.
- **Done:** fixed in `e9b60e8`.

#### ARL-07: FILES.md named a test file that is now a folder

- **Evidence:** `packaging/FILES.md:5` named `crates/odc-service/tests/packaging.rs`, split into a folder of topics in Phase 11a Task 64 (`9a81e61`, 2026-11-24), and listed only its first checks.
- **Done:** fixed in `3d248b5`: the folder, what it checks (the README's list and the product's crates included), and what the package test checks.

#### ARL-08: The removal script's comment on `-q` was false

- **Evidence:** `pre_remove` said "`-q` drops systemctl's hint that the GPU-rank unit has no [Install] section" (`packaging/arch/opendeepcool.install:65–67` at `913c0eb`). The GPU-rank unit has had `[Install] WantedBy=opendeepcool.service` since Phase 6 (`0ca9aef`); the hint was the sensor-detection modules unit's (the comment at `3f99c50`), which left in Phase 11a (`e50a8dd`). systemctl(1): `-q` suppresses "the results of various commands"; "Errors are always printed".
- **Done:** fixed in `559b24e`, a comment only.

#### ARL-09: Arch's wiki says removal keeps a system account; the PRD says the guidelines are silent

- **Evidence:** the Arch Wiki, Users and groups: "A later removal of a package does not remove the automatically created user/group (UID/GID) again. This is intentional because any files created during its usage would otherwise be left orphaned as a potential security risk." The PRD's Decisions Log, "Packaging guidelines": "Arch's guidelines are silent on deleting the account and the saved data at uninstall, so that decision (2026-10-24) stands" (`opendeepcool-lp360.prd.md:653`). The package deletes both (`post_remove`), the owner's decision.
- **The mitigation in place:** `post_remove` removes `/var/lib/opendeepcool` before `userdel` ("Files first, then the account", `opendeepcool.install:95–96`), and the account can leave no other file: `ProtectSystem=strict` makes everything read-only but the state directory and the API file systems, `PrivateTmp=yes` gives the units their own temporary folders, removed when they stop, and `RemoveIPC=yes` removes the account's shared memory and queues when the last unit stops (systemd.exec(5)); `pre_remove` stops the service. The one thing left behind is ARL-02's device node.
- **Recommendation:** keep the decision; the wiki's risk is covered. But the Decisions Log's premise should name the wiki's note and the mitigation instead of "silent". A question for the owner (section 10).
- **Done (Sub-phase 9, 2026-12-07):** fixed in `7bab9cc`, as the owner answered: keep deleting the account and the group, the decision of 2026-10-24 (plan D14, Q10).
  - The Decisions Log's row "Packaging guidelines" no longer says Arch's guidelines are silent. It cites the wiki's note ([Users and groups, Group list](https://wiki.archlinux.org/title/Users_and_groups#Group_list), read 2026-12-07).
  - It also gives the mitigation: the state folder goes before the account; the units' sandbox (`ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `RemoveIPC=yes`) lets the account keep nothing else; and since ARL-02's fix, the cooler's node goes back to root before the group goes.
  - FILES.md and the README make no such claim.
  - The Phase 11 solution review repeats the old premise in its list of the owner's decisions (`phase-11-packaging-final-validation.review.md:360`). It is history and stays as it is.

#### ARL-10: The build flags, LTO and codegen units: judged, left

- **Evidence:** section 3, "makepkg.conf's flags": only `RUSTFLAGS` reaches the build, and the programs have every hardening Arch's security guidelines ask. The Rust package guidelines' template sets no profile option. The Cargo Book: `lto = false` "performs thin local LTO", and release builds use 16 codegen units. The installed package is 9.23 MiB (`pacman -Qi`); the service costs well under one percent of one core (0.17 % at Phase 11a's baseline, as the plan's Sub-phase 10 quotes it).
- **Recommendation:** no change. Fat or thin LTO and one codegen unit would make the programs somewhat smaller and faster, at the price of a longer build on every AUR user's PC and in the ten-minute package test; nothing in the guidelines asks for it. If size matters for the releases, measure `lto = "thin"` and `codegen-units = 1` in Phase 13. The owner's `panic = "abort"` and `overflow-checks = true` stay.

#### ARL-11: The programs have no shadow stack or indirect branch tracking

- **Evidence:** `readelf -n` shows no `GNU_PROPERTY_X86_FEATURE_1_AND` note in the five programs. namcap 3.6.0's `elfnoshstk` rule exists but is switched off (`enable = False`, `Namcap/rules/elffiles.py`), which is why Phase 11's expected warning never came. Rust's control-flow protection is unstable: `-Z cf-protection`, nightly only, and the standard library must be rebuilt with it (the Rust Unstable Book).
- **Recommendation:** none on stable Rust; a known gap, as the Phase 11 plan expected.

#### ARL-12: The units need systemd 257; `depends` names `systemd` without a version

- **Evidence:** `u!` in the sysusers file is "Added in version 257" (sysusers.d(5)); `RestartSteps=` and `RestartMaxDelaySec=` in version 254 (systemd.service(5)). Arch's `systemd` package is at 262 (`pacman -Si`, 2026-11-26). On an older systemd, sysusers would refuse the `u!` line and the account wouldn't exist.
- **Recommendation:** no change: Arch doesn't support partial upgrades, and the Arch-based distributions OpenDeepCool targets use Arch's packages (AGENTS.md rule 14). If Phase 13 wants a floor for derivatives that hold packages back, `systemd>=257` is the one to add.

#### ARL-13: The icon is an SVG only

- **Evidence:** the Icon Theme Specification: "Minimally you should install a 48x48 icon in the hicolor theme. This means installing a PNG file…", and "installing a svg icon in $prefix/share/icons/hicolor/scalable/apps means most desktops will have one icon that works for all sizes". hicolor's `index.theme` gives `scalable/apps` sizes 1 to 256, so the lookup finds the SVG for every size; gtk4 depends on librsvg, which renders it.
- **Recommendation:** none: a PNG would be a binary file, which the repository refuses (the commit guard), or a build step with a new tool. A note.

#### ARL-14: The dev copy's drop-ins and the shared state directory (SEC-04's lead)

- **Evidence:** the dev service's drop-in sets `StateDirectoryMode=0750` (`tools/dev/opendeepcool-dev.conf:9`), and so does the parity run's drop-in in `/run` (`crates/odc-e2e/src/dev_interface.rs`, `DEV_LINES`), so the tests can read the frame recording. The dev GPU-rank drop-in names no mode (`tools/dev/opendeepcool-gpu-rank-dev.conf`), so since `a5b4e3f` each run of the helper sets 0700. The helper runs only while no ranking exists and before the service (`Before=`), so the service's start sets 0750 last; only a helper started by hand while the dev service runs would leave 0700 until the next restart.
- **Recommendation:** none; development only, and consistent in the normal order. A note for the code review.

#### ARL-16: `pacstrap -N` exits 0 when it fails, and the root step trusted its status (Sub-phase 9, 2026-12-07)

- **Evidence:**
  - In unshare mode, pacstrap does its work in a child `bash` (`$mount_unshare bash -c "$(declare_all); pacstrap"`). Then it removes its copy of the configuration (`rm "$tmpfile"`), the script's last command, whose status becomes pacstrap's (`/usr/bin/pacstrap`, arch-install-scripts 31).
  - I ran `pacstrap -N -c` rootless in a scratch folder, with a configuration that lists no repository. It printed "error: no usable package repositories configured." and "==> ERROR: Failed to install packages to new root", and exited 0.
  - `arch-chroot -N` ends with its unshare command, so it keeps the command's status.
- **Effect:** a root that failed to build, with a mirror down or the network gone, passed the root step. The run then failed at a later step, for a reason that doesn't name the cause. The run as a whole still failed: no false pass.
- **Fix:** `b2d5d00`, corrected in `78cdac7`.
  - The root step also fails on pacstrap's own error line, `==> ERROR:`, which pacstrap prints only through `die`, just before it exits, and gives the last lines of its error output.
  - `b2d5d00` read both outputs, and the package test on it failed at its root step, on a root pacstrap had built well (`/tmp` held no new file after that run either). pacman passes a package's scriptlet lines on to its standard output, and in every rootless root the keyring's scriptlet prints its own "==> ERROR: There is no secret key available to sign with.", because `pacman-key` finds no secret key there, while pacstrap goes on. A rootless `pacstrap -N -c` of `archlinux-keyring` alone, under `target/`, showed the two outputs apart: that line on the standard output; pacstrap's own errors and pacman's warnings, the fallback's among them, on the error output (pacstrap: `error() { out "==> ERROR:" "$@"; } >&2`).
  - `78cdac7` reads only the error output, for both pacstrap's error and libalpm's fallback.
  - **Tests:** unit tests hold both outputs apart, verbatim from these rootless runs, with a made-up root path. A good root with the keyring's line passes; the failed pacstrap fails; libalpm's fallback to `/tmp` fails (its warning as libalpm writes it, with pacman's prefix).
  - **Before each change**, a test failed. At `a9ee8b3` the failed pacstrap's test failed, since the step read only the fallback's warning. At `b2d5d00` the good root's test failed, since the step read both outputs.

## 6. Evidence

- **namcap**, 3.6.0: `namcap PKGBUILD`: no output; `namcap -i PKGBUILD`: "Missing Contributor tag" only. `namcap -m` on the Phase 11a sign-off package: five `unused-sodepend` lines for the loader, `dependency-implicitly-satisfied graphene`, five `dependency-not-needed` lines; the package test's unit test holds this output verbatim (compared with `diff`). On `c6fe535`'s package, in the root: "no error, and 10 warnings, each explained".
- **readelf** on the five programs of that package: `NEEDED` lists (the app: gtk4, pango, cairo, graphene, gio, gobject, glib, libgcc_s, libm, libc, the loader; the others: libgcc_s, libc, the loader, and libm for the service), `FLAGS BIND_NOW`, `FLAGS_1 NOW PIE`, a `GNU_RELRO` segment, a `GNU_STACK` segment marked `RW`, no RPATH or RUNPATH, no GNU property note.
- **makepkg**: `/etc/makepkg.conf` (`OPTIONS=(strip docs !libtool !staticlibs emptydirs zipman purge debug lto)`, `LTOFLAGS="-flto=auto"`), `/etc/makepkg.conf.d/rust.conf` (`RUSTFLAGS="-C force-frame-pointers=yes"`), `/usr/share/makepkg/buildenv/lto.sh` and `rust.sh`, pacman 7.1.0. `grep` of `Cargo.lock`: no `cc` package. `makepkg --printsrcinfo` matched `.SRCINFO` after each change.
- **shellcheck** 0.11.0 on `opendeepcool.install`: nothing; with `-o all`, `SC2250` and `SC2249` only. The framed PKGBUILD without `checkdepends` in its use list: `SC2034 checkdepends appears unused`.
- **systemd 262:** `systemd-analyze verify --root=<scratch>` of both system units: no output, exit 0. `systemd-analyze security --offline=true`: 0.4 and 0.4 for the system units, 0.6 for the user unit (`--user`), the open items as in the security review.
- **udev:** `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules`: 2 of 2; `/sys/class/hidraw/<the cooler's node>/uevent`: `MAJOR`, `MINOR`, `DEVNAME`; `grep hidraw /usr/lib/udev/rules.d/*.rules`: no rule sets a group; systemd's `update_devnode()` and `udev_node_apply_permissions_impl()` as quoted in ARL-02.
- **desktop-file-validate**, desktop-file-utils 0.28: no output for the entry; two hints, exit 0, for a copy without `Settings`. `xmllint --xpath 'local-name(/*)'` on the icon: `svg`; on a broken SVG: exit 4.
- **pacman** queries (read-only): `pacman -Qo` for the graphene library, `xmllint`, `setpriv`, `dbus-daemon`, `systemd-analyze`, `userdel`, `pw-record`, `pkexec`, `pci.ids`; `pacman -Si` for gtk4, base-devel and its members, base, libxml2, graphene, pipewire-audio, rust; `pacman -Qi opendeepcool`; the hooks in `/usr/share/libalpm/hooks/` and `systemd-hook`.
- **The history:** `git log -S` for `compute_bounds` (`570ee26`, `6f2f8cf`, `5b1b64c`) and `WantedBy=opendeepcool.service` (`0ca9aef`); the removal script's comment at `3f99c50`; the packaging test's split (`9a81e61`).

## 7. Proposed improvements and their justification

| Improvement | Why | Status |
|---|---|---|
| namcap on the built package in the package test | the PRD's "namcap's binary checks"; Arch's `makechrootpkg -n`; ARL-03 slipped through | Done, `ceaed86` |
| `graphene` in `depends` | "Do not rely on transitive dependencies"; namcap's warning | Done, `caf3e9b` |
| `checkdepends=('libxml2' 'util-linux')` | the PKGBUILD article's `checkdepends` and base-devel note; clean chroots hold base-devel only | Done, `0b2327a` |
| desktop-file-validate and an SVG check | the Desktop Entry and Icon Theme Specifications; every other installed file has a checker | Done, `c6fe535` |
| Phase 13 in the PKGBUILD and FILES.md | plan D6 | Done, `e9b60e8` |
| FILES.md's test folder | the split of `9a81e61` | Done, `3d248b5` |
| The `-q` comment | the GPU-rank unit has an `[Install]` section | Done, `559b24e` |
| Give the cooler's node back at uninstall | rule 7; udev preserves a group no rule sets | Question 1 (ARL-02) |
| Correct the Decisions Log's premise on the account | the Arch Wiki, Users and groups | Question 2 (ARL-09) |
| LTO, one codegen unit | smaller, slightly faster programs, longer builds | Not now; measure in Phase 13 (ARL-10) |
| `systemd>=257` | the units' oldest systemd | Not now (ARL-12) |

(Sub-phase 9, 2026-12-07.) The owner answered questions 1 and 2 "all as recommended" (plan D14). ARL-02 is done in `bc8672e` and `aaf801b`, and ARL-09 in `7bab9cc`. Two improvements were added:

- the package test's own pacman cache (ARL-15, `a9ee8b3`), which keeps the test's promise to change nothing on the PC;
- its reading of pacstrap's own error (ARL-16, `b2d5d00` and `78cdac7`), so that a failed root build fails where it happens.

## 8. Changes actually implemented

1. **graphene** (`caf3e9b`): `packaging/arch/PKGBUILD` (`depends`), `packaging/arch/.SRCINFO`.
2. **namcap in the package test** (`ceaed86`): `crates/odc-pkg-test/src/run.rs` (namcap in the root's packages, the `namcap` check after the AUR build, `namcap_findings`, four unit tests), `crates/odc-pkg-test/src/main.rs` (its description), `AGENTS.md` (Commands, `--only package`).
3. **checkdepends** (`0b2327a`): the PKGBUILD and `.SRCINFO`; `crates/odc-pkg-test/src/candidate.rs` (the root gets them); `crates/odc-service/tests/packaging/pkgbuild.rs` (pinned, with the reason) and `main.rs` (its comment); `crates/odc-e2e/tests/arch_tools.rs` (the shellcheck framing).
4. **Phase 13** (`e9b60e8`): the PKGBUILD's two comments, `packaging/FILES.md`.
5. **FILES.md's tests** (`3d248b5`): `packaging/FILES.md`.
6. **The `-q` comment** (`559b24e`): `packaging/arch/opendeepcool.install`.
7. **The launcher entry and the icon** (`c6fe535`): `crates/odc-e2e/tests/arch_tools.rs`, `.github/workflows/ci.yml`.

**What changed in behaviour:** the package depends on `graphene` and, for its tests, on `libxml2` and `util-linux`, which every Arch system has; the package test installs namcap in its root and runs one more check; the Arch tools test checks two more files. No unit, rule, policy, installed path or program changed, and the scriptlets run the same commands. No frame, D-Bus name, method, error or state key, settings key, polkit action or pixel changed.

**Sub-phase 9 follow-up (2026-12-07):**

8. **The cooler's node at the uninstall** (`bc8672e`):
   - `packaging/arch/opendeepcool.install`: `_odc_sys` and `_odc_dev`, the device trees, which the tests point at fake ones; `_odc_lp360`; `_odc_cooler_nodes`, which `post_remove` calls after the counters;
   - `crates/odc-service/tests/packaging/main.rs` (`post_remove_runs`), `scriptlets.rs` (the test) and `pkgbuild.rs` (the two new functions in the list of what the scriptlets may run);
   - `crates/odc-testkit/src/fake_tree.rs` (`usb_hid`) and `crates/odc-testkit/tests/sysfs_usb.rs` (its layout, which `odc-device`'s lookup finds);
   - `packaging/FILES.md`, the PRD's System Footprint and the README.
9. **The cooler's node at the teardown** (`aaf801b`): `tools/dev/src/system.rs` (`lp360_nodes`); `tools/dev/src/install.rs` (`nodes_to_reset`, the reset in `remove_root` before the manifest's removals, a test); the PRD's dev rule row.
10. **The account's decision** (`7bab9cc`): the PRD's Decisions Log, "Packaging guidelines".
11. **The package test's own cache** (`a9ee8b3`): `crates/odc-pkg-test/src/root.rs` (`Root::cache`, `pacman_config`, `pacman_conf`, `cache_dirs`, the fallback check, two tests); `run.rs` (the root step's note); `main.rs` (its description).
12. **pacstrap's error** (`b2d5d00`, corrected in `78cdac7`): `crates/odc-pkg-test/src/root.rs` (`pacstrap_said`, three tests).

**What changed in behaviour (Sub-phase 9):**

- Outside a chroot, the uninstall now runs `chown` and `chmod` on each of the cooler's hidraw nodes still in the group, and `odc-dev teardown` does the same for the dev group.
- The package test downloads into its own folder, and fails on libalpm's fallback and on pacstrap's own error.
- No unit, rule, policy, installed path or program changed. No frame, D-Bus name, method, error or state key, settings key, polkit action or pixel changed.

**The license in the System Footprint (Sub-phase 10, 2026-12-16):**

13. **The license's row** (`67b3192`): the PRD's System Footprint, one row in its "Finished app" table, after the desktop entry and the icon, the other `/usr/share` rows.
    - **Why:** the orchestrator's documentation check in Sub-phase 10 found that the table named 16 of the 18 paths `packaging/FILES.md` lists under "Installed by the package". The license's folder, `/usr/share/licenses/opendeepcool/`, and its `LICENSE` were missing. `FILES.md` has listed both since `c3ad44e` (Phase 11, 2026-11-10), the PKGBUILD has installed the file since `faac6c6` (2026-11-11), and the README has listed both since `76d285a` (2026-11-16). AGENTS.md rule 7 asks for every installed file in the README's "Installed on your system" and in the PRD's System Footprint. A test holds the README to `FILES.md` (`crates/odc-service/tests/packaging/files_md.rs`), but no test reads the PRD, and the review of Sub-phase 5 compared `FILES.md` with the PKGBUILD and the README only (section 2), so it missed the gap too.
    - **The row:** its "Why" gives Arch's reason, from Arch's own documentation (section 12). The PKGBUILD names `MIT`; each license a package names needs its entry in `/usr/share/licenses/`; and MIT is a license family, so the package provides its own file there, as for a custom license. Its "Removed by" is `pacman -R`.
    - **Other lists:** none of the PRD, `AGENTS.md` or the README holds another list of installed paths that lacks the license (section 9), so nothing else changed.

**What changed in behaviour (Sub-phase 10, 2026-12-16):** nothing. One row of the PRD changed. No installed path, file, program, unit, rule, policy or test changed: `FILES.md`, the README and the PKGBUILD were already right.

## 9. Tests and validation results

All on this PC, one at a time. The guard ran fmt, clippy with `--all-features`, the whole test suite and the udev rules check at each of the seven commits.

| Check | Result |
|---|---|
| `cargo test --workspace` at the start (`913c0eb`) | 765 passed, 0 failed, 6 ignored, 118 suites, as Sub-phase 4 ended |
| `cargo test --workspace`, through the guard, final tree (`c6fe535`) | 770 passed, 0 failed, 6 ignored, 118 suites (four package test unit tests, one Arch tools test) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, through the guard at each commit, and by hand for `odc-pkg-test` |
| `cargo fmt --all --check` | Passed, through the guard |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | 2 of 2, by hand and through the guard |
| `cargo run -p odc-e2e -- --only package --require container`, on `c6fe535` with a clean tree | Passed, 27 of 27, container real, about ten minutes: the root with namcap and the 17 dependencies (13 `depends`, 2 `makedepends`, 2 `checkdepends`); the AUR way built with `check()`; **namcap: no error, and 10 warnings, each explained**; all 18 paths of FILES.md with their modes; the account locked; nothing on; the switch; an administrator's 13 changes removed; two builds alike byte for byte; the GitHub way (differs only in `.BUILDINFO` and `.MTREE`); the upgrade; the signed tags; the root as pacstrap left it; the host's power counters as they were. 26 checks at the baseline, one new |
| `namcap PKGBUILD` | No output; `-i`: the Contributor note only |
| `namcap -m` on the Phase 11a sign-off package | 11 warnings, one of them graphene (ARL-03) |
| `shellcheck opendeepcool.install` | Nothing; `-o all`: style only |
| `makepkg --printsrcinfo` against `.SRCINFO` | Equal after each change |
| `systemd-analyze verify`, both system units, scratch root | Passed |
| `systemd-analyze security --offline=true` | 0.4, 0.4 and 0.6, unchanged |
| `desktop-file-validate` on the entry | No output |
| The new tests against their faults | The namcap check fails on the Phase 11a package's output; desktop-file-validate's hints and a broken SVG fail the new test; shellcheck fails the old framing with `checkdepends` |
| `cargo deny check` | Passed: advisories, bans, licenses and sources ok, no warning (no dependency changed; run as a check) |
| `cargo run --locked -p odc-guard -- history` | Passed: 435 commits checked, 0 binary files in the tree |

**Not run, and why:** layer 2, the bindings check, the weston tests, `--only app`, `--only gpu-rank` and `--only sensors`: none of my changes touches `odc-protocol`, `odc-render`, the GPU helper's structures, `odc-app`, `odc-ui-e2e`, `odc-gpu-rank` or `odc-sensors`.

**Deferred:**

- to Sub-phase 10 (plan D1): the final package installed with `pkexec pacman -U` carries the new `depends`; the real-cooler runs (`--only device`, `display`, `service`, `music`, `app_real`, the baseline and the full run) as for every specialist, though none of my changes touches what they test;
- to the sign-off's CI run: the new Arch tools test in CI's container, with `desktop-file-utils` named, and RST-03's `--all-features` lint;
- to the next real uninstall (Phase 13's fresh install, before the beta): ARL-02's node, with `stat` on it after `pacman -R`.

**Sub-phase 9 follow-up (2026-12-07).** All on this PC, one at a time, with heavy commands never in parallel. The guard ran build, the whole test suite, clippy with `--all-features`, fmt, the documentation with warnings as errors and the udev rules check at each commit that runs its Rust checks.

| Check | Result |
|---|---|
| `cargo test --workspace` at the start (`f8318af`) | 795 passed, 0 failed, 6 ignored, 119 suites, as the brief gave them |
| `cargo test --workspace`, by hand before each code commit and through the guard | 797 after `bc8672e`, 798 after `aaf801b`, 800 after `a9ee8b3`, 803 after `b2d5d00` and after `78cdac7`; each 0 failed, 6 ignored, 119 suites |
| The suites I changed | the packaging tests 21 of 21 (one new); `odc-dev` 10, 2 and 3 (one new); the test kit's `sysfs_usb` 3 (one new); `odc-pkg-test` 16 (five new) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, through the guard at each commit, and by hand for `odc-testkit`, `odc-service`, `odc-dev` and `odc-pkg-test` |
| `cargo fmt --all --check` | Passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items`, on `78cdac7` | Both passed |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | 2 of 2, by hand and through the guard |
| `cargo run -p odc-e2e -- --only package --require container` on `a9ee8b3`, clean tree | Passed, 27 of 27, container real. The root: 331 packages, 269 of them downloaded into the run's own cache |
| The same on `b2d5d00` | Failed at its root step, the fourth check: ARL-16's first fix read the keyring scriptlet's line (section 5). The run's last checks passed: the host's power counters as they were, the root removed |
| The same on `78cdac7`, clean tree, after the last commit that touches the package test | Passed, 27 of 27, container real, about ten minutes. The root: 331 packages, 269 downloaded into the run's cache. namcap: no error, and 10 warnings, each explained. Two builds alike byte for byte; the GitHub way differs only in `.BUILDINFO` and `.MTREE`; the upgrade; the signed tags; the root as pacstrap left it; the host's power counters as they were |
| `/tmp`, counted with `ls /tmp \| grep -c 'pkg.tar.zst'` before and after each of the three runs | 0 and 0 each time, and no entry of any kind new after any run, so I removed nothing. Over the whole session two empty folders appeared, `proc-macro-srv…`: they were made by the editor's rust-analyzer (its proc-macro servers, still running), not by a test, so they stay |
| `coredumpctl list` before and after | No new entry; the last is still the one of 2026-12-02 |
| shellcheck 0.11.0 on `opendeepcool.install` | Exit 0, nothing. With `-o all`: SC2250 (26) and SC2249 (1), style, and three SC2312 notes on `$(cat …)` and `$(stat …)`, whose status is dropped on purpose: a missing attribute or node means "not the cooler's". At `f8318af`, SC2250 (15) and SC2249 (1) |
| `namcap PKGBUILD` | No output; `-i`: the Contributor note only |
| `cargo deny check` | advisories, bans, licenses and sources ok |
| `cargo run -p odc-guard -- history` | Passed: 520 commits checked, 0 binary files in the tree |
| The new tests against the old code | The scriptlet test and `odc-dev`'s failed before ARL-02's changes; the failed pacstrap's test failed at `a9ee8b3`; the good root's test failed when the step read both outputs, as `b2d5d00` did |
| Two rootless pacstrap probes | `pacstrap -N -c` with no repository, in the scratch folder: exit 0 after "==> ERROR: Failed to install packages to new root". `pacstrap -N -c` of `archlinux-keyring` alone, under `target/`: exit 0, the keyring's "==> ERROR:" on the standard output, pacman's warnings and errors on the error output. I removed both roots afterwards, inside the same user namespace |

**Not run (Sub-phase 9), and why:** layer 2, the bindings check, the weston tests, `--only app`, `--only gpu-rank` and `--only sensors`. None of my changes touches `odc-protocol`, `odc-render`, the GPU helper's structures, `odc-app`, `odc-ui-e2e`, `odc-gpu-rank` or `odc-sensors`. `odc-device` is untouched too: `FakeTree::usb_hid` is in the test kit, and its test only calls the device crate's lookup over a fake tree.

**Deferred (Sub-phase 9):**

- to Phase 13's fresh install, before the beta: a real `pacman -R`, then `stat` on the cooler's node (`root:root`, mode 0600 expected);
- a real `odc-dev teardown` with ARL-02's change, on a PC with the dev setup installed (a system change);
- to Sub-phase 10: nothing new. `--only device`, `display`, `service`, `music` and `app_real` test nothing I changed. The final package installed with `pkexec pacman -U` carries the new `post_remove`, whose removal is Phase 13's.

**The license in the System Footprint (Sub-phase 10, 2026-12-16).** All on this PC, read-only apart from the two commits. No code, packaging or test changed, so the guard ran no Rust checks, as the brief expected.

| Check | Result |
|---|---|
| `git status` and `HEAD` at the start | Clean, at `6c9a8d1`, as the brief gave them |
| Each path of `FILES.md`'s "Installed by the package" in the PRD's System Footprint (from its heading to the Decisions Log), by its full path or, for the programs' row, by its folder and its name | At `6c9a8d1`, 16 of 18: `/usr/share/licenses/opendeepcool/` and `/usr/share/licenses/opendeepcool/LICENSE` missing, as the orchestrator found. At `67b3192`, 18 of 18 |
| The same 18 paths in the README's "Installed on your system" | 18 of 18, unchanged |
| The cells in each line of the "Finished app" table at `67b3192` | 4 in each of its 18 lines, the header and the separator included |
| Another list of installed paths in the rest of the PRD, `AGENTS.md` and the README: `grep` for `/usr/bin/`, `/usr/lib/`, `/usr/share/`, the packaged files' own names, `licen`, `FILES.md`, "Installed on your system" and "every file" | None to change. The PRD's other matches describe the packaging or name kinds of item, and none lists the package's paths: Core Capabilities ("Clean install and uninstall, with every installed piece documented"), Technical Approach's packaging notes (the programs' folder), Phase 11's scope ("install and uninstall docs listing every file") and the Decisions Log's "Uninstall" row ("files, the system user and group, …"). The System Footprint's development table lists the dev copy's files, and the dev setup installs no license (`grep` of `tools/dev/src/` finds none). `AGENTS.md` has only rule 7, which names the two lists. The README's Uninstall section points to the "Installed on your system" tables, which list both paths |
| Readers of the PRD and of this report among the Rust sources: `grep` of `crates/` and `tools/` for their file names, `prds/` and `deep-review` | None, so no test reads either |
| The guard at `67b3192` | "no Rust checks: the commit touches no code, packaging, design, guard, CI or document the tests read" |
| `cargo run -p odc-guard -- history`, at `67b3192` | Passed: 548 commits checked, 0 binary files in the tree (547 at `6c9a8d1`) |

**Not run (Sub-phase 10, 2026-12-16), and why:** the build, `cargo test --workspace`, clippy, fmt, the documentation, `cargo deny`, `udevadm verify`, the bindings check, the weston tests and every `odc-e2e` run, the package test included. The two commits touch only the PRD and this report, which no build, test or package reads (above). The orchestrator's runs on `6c9a8d1` stand for the code, which is unchanged.

**Deferred (Sub-phase 10, 2026-12-16):** nothing.

## 10. Remaining concerns and recommendations

- ARL-02 is the one gap in rule 7 I found; it waits for the owner.
- ARL-10 to ARL-14 are notes; ARL-10 and ARL-12 are worth a look in Phase 13, once releases exist.
- Phase 13's first release must fill `validpgpkeys` and the checksum before the tag is announced (SEC-13); the package test's signed-tag checks already cover the mechanism.
- For the code reviewer (Sub-phase 8): the namcap check's explained list must follow the PKGBUILD's `depends`; a unit test keeps every explained dependency within it, and a new run-time dependency fails the check until it is explained. ARL-14's dev-only order.

**Sub-phase 9 follow-up (2026-12-07):**

- Both questions are answered (plan D14) and done. ARL-02's real check waits for Phase 13's uninstall: after `pacman -R`, `stat` on the cooler's node should show `root:root` and mode 0600.
- pacstrap's copy of the configuration, `/tmp/pacman.conf.XXXX`, stays only if pacstrap itself is killed: in `-N` mode its last command removes it, whether or not the install failed. A killed package test also leaves its work folder under `target/`, which the next run's start removes, as before.
- ARL-15 and ARL-16 come from pacman and arch-install-scripts: libalpm's `TMPDIR` test, and pacstrap's status in `-N` mode. I didn't check whether either is reported upstream (**unverified**); the package test no longer depends on either.

### Questions for the owner

(Sub-phase 9, 2026-12-07.) Both questions below are answered: "all as recommended" (plan D14, 2026-12-04), and both are done (ARL-02, ARL-09). The follow-up has no new question.

1. **ARL-02, the cooler's node after the uninstall.** udev keeps a node's group when no rule sets one, so after `pacman -R` the cooler's node keeps the deleted group's number, mode 0660, until the cooler is plugged in again or the PC restarts; the PRD, FILES.md and the README say the uninstall undoes it at once. Should `post_remove` (and `odc-dev teardown`) give the node back to root itself, as they do for the power counters, touching only a node whose group is still OpenDeepCool's? **Recommendation:** yes, with a scriptlet test, checked at the next real uninstall. Otherwise the three documents should say the node keeps the number until the cooler is plugged in again or the PC restarts.
2. **ARL-09, the account at uninstall.** The Arch Wiki, Users and groups, says package removal keeps a system account on purpose, because files it made would be left owned by a number a later account may get. OpenDeepCool deletes it (owner, 2026-10-24), and the Decisions Log says Arch's guidelines are silent on it. **Recommendation:** keep deleting it, since the state folder goes first and the sandbox lets the account write nothing else (ARL-02 aside); correct the Decisions Log row to name the wiki's note and this mitigation.

### Scope overlap

- `crates/odc-pkg-test/` (ARL-01, ARL-04): the package test is the packaging's own test; the change adds one check and one package to its root.
- `crates/odc-service/tests/packaging/` and `crates/odc-e2e/tests/arch_tools.rs` (ARL-04, ARL-05): the tests that read the PKGBUILD and the packaging files.
- `.github/workflows/ci.yml` (ARL-05): one package in the test job's install line, for the new check.
- `AGENTS.md`, Commands (ARL-01): a few words in the description of `--only package`, as the rule "When a rule or command changes, update this file in the same commit" asks; no rule changed.
- Nothing of the units' hardening, the program code, the app or the Rust idiom was changed.
- (Sub-phase 9, 2026-12-07.)
  - `crates/odc-testkit/` (`FakeTree::usb_hid` and its test): the scriptlet's test needs a USB HID node laid out as the kernel does. Nothing else in the test kit changed.
  - `tools/dev/` (the teardown) and the README: plan D14's Q9 names them.
  - `crates/odc-pkg-test/` (ARL-15, ARL-16): the package test is the packaging's own test.
  - No product program, unit, rule or policy changed.

## 11. Git commit information

| Commit | Subject |
|---|---|
| `caf3e9b` | fix: Phase 12 Arch, the package depends on graphene, a library the settings app links |
| `ceaed86` | test: Phase 12 Arch, the package test runs namcap on the package it builds |
| `0b2327a` | build: Phase 12 Arch, the PKGBUILD names the programs its check() needs |
| `e9b60e8` | docs: Phase 12 Arch, the PKGBUILD and FILES.md name the releases as Phase 13 |
| `3d248b5` | docs: Phase 12 Arch, FILES.md names the folder its tests are in and what they check |
| `559b24e` | docs: Phase 12 Arch, the removal script says what systemctl's -q leaves out |
| `c6fe535` | test: Phase 12 Arch, the launcher entry and the icon pass their specifications' checkers |
| This report's own commit (a commit can't name its own hash; the tracking file lists it) | docs: Phase 12 Arch Linux review, the report of Sub-phase 5 |
| `bc8672e` (Sub-phase 9, 2026-12-07) | fix: Phase 12 Arch, the uninstall gives the cooler's device node back to root before the group goes |
| `aaf801b` (Sub-phase 9) | fix: Phase 12 Arch, odc-dev teardown gives the cooler's device node back to root before the group goes |
| `7bab9cc` (Sub-phase 9) | docs: Phase 12 Arch, the packaging decision cites the Arch Wiki on keeping a removed package's account |
| `a9ee8b3` (Sub-phase 9) | fix: Phase 12 Arch, the package test downloads into its own cache, never into /tmp |
| `b2d5d00` (Sub-phase 9) | fix: Phase 12 Arch, the package test's root step fails when pacstrap fails |
| `78cdac7` (Sub-phase 9) | fix: Phase 12 Arch, the root step reads only pacstrap's error output for its failure |
| This follow-up's own commit (Sub-phase 9; the tracking file lists it) | docs: Phase 12 Arch Linux review, the Sub-phase 9 follow-up for Q9, Q10 and the package test's /tmp leftovers |
| `67b3192` (Sub-phase 10, 2026-12-16) | docs: Phase 12 Arch, the PRD's System Footprint names the package's license folder and file |
| This correction's own commit (Sub-phase 10, 2026-12-16; the tracking file lists it) | docs: Phase 12 Arch Linux review, the Sub-phase 10 correction for the license missing from the System Footprint |

## 12. Official documentation and technical references

All read on 2026-11-26. The local manual pages are those of the installed packages: pacman 7.1.0, systemd 262, namcap 3.6.0, shellcheck 0.11.0, desktop-file-utils 0.28.

- The Arch Wiki, Arch package guidelines (oldid 872747), <https://wiki.archlinux.org/title/Arch_package_guidelines>: package etiquette (`/usr/local`, underscore-prefixed variables, `/usr/lib/$pkgname/` instead of `/usr/libexec`, `.install` messages, dependencies "the most common packaging error", namcap on "the resulting package tarball"), "Do not rely on transitive dependencies", "List all direct library dependencies", package sources (HTTPS, PGP signatures, tags), directories, licenses (SPDX; package sources 0BSD, RFC 40 and 52), reproducible builds.
- The Arch Developer Manual, Rust package guidelines (modified 2026-07-22), <https://manual.archlinux.page/package-guidelines/rust/> (from <https://wiki.archlinux.org/title/Rust_package_guidelines>): `prepare()`, `build()`, `check()` with `--workspace`, `RUSTUP_TOOLCHAIN`, `CARGO_TARGET_DIR`, `--frozen`, `--locked --target host-tuple`, the LTO note ("Disabled lto only affects intermediate C/C++ objects"), `libgcc` and `glibc`.
- The Arch Developer Manual, Security package guidelines (modified 2026-08-09), <https://manual.archlinux.page/package-guidelines/security/> (from <https://wiki.archlinux.org/title/Arch_package_guidelines/Security>): RELRO, PIE, NX, RPATH, the systemd hardening list, `systemd-analyze security`, "Namcap also reports some security issues".
- The Arch Wiki, PKGBUILD (oldid 882712), <https://wiki.archlinux.org/title/PKGBUILD>: `depends` ("should list all direct first level dependencies even when some are already declared transitively"), `makedepends` and `checkdepends` (base-devel "is assumed to be already installed … Dependencies of this package should not be included"; `pactree -rsud1`), `backup`, `options`, `install` ("Do not end the script with exit"), `validpgpkeys`, integrity, shellcheck's suggested exclusions.
- The Arch Wiki, AUR submission guidelines (oldid 891182), <https://wiki.archlinux.org/title/AUR_submission_guidelines>: the maintainer line, "Add a LICENSE file and/or a REUSE.toml file", the 0BSD license, `.SRCINFO`.
- The Arch Wiki, namcap (oldid 888908), <https://wiki.archlinux.org/title/Namcap>: PKGBUILDs and package files, `E:`, `W:`, `I:`, `--machine-readable`, the tags file.
- The Arch Wiki, systemd, <https://wiki.archlinux.org/title/Systemd>: unit load paths ("units provided by installed packages" in `/usr/lib/systemd/system/`), drop-ins, "By default, Arch Linux does not make use of systemd presets, and does not enable most services on installation", `99-default.preset`.
- The Arch Wiki, polkit, <https://wiki.archlinux.org/title/Polkit>: actions "located in /usr/share/polkit-1/actions", `allow_any`, `allow_inactive`, `allow_active`, `auth_admin`.
- The Arch Wiki, udev, <https://wiki.archlinux.org/title/Udev>: "The udev rules shipped with various packages are found in /usr/lib/udev/rules.d/", `/etc` precedence, "the rules are not re-triggered automatically on already existing devices".
- The Arch Wiki, Users and groups, <https://wiki.archlinux.org/title/Users_and_groups>: system users from systemd-sysusers; "A later removal of a package does not remove the automatically created user/group (UID/GID) again …"; the move to fully locked system accounts.
- makechrootpkg(1), devtools, <https://man.archlinux.org/man/makechrootpkg.1>: "mkarchroot <chrootdir>/root base-devel"; "-n Run namcap on the build package".
- PKGBUILD(5), makepkg.conf(5) (`lto`, `LTOFLAGS`, `debug`, `strip`, `autodeps`) and alpm-hooks(5) ("Hooks are run in alphabetical order of their file name"; Path triggers; "Installations are considered an upgrade if the package or file is already present"), pacman 7.1.0, local; online at <https://man.archlinux.org/man/PKGBUILD.5>, <https://man.archlinux.org/man/makepkg.conf.5>, <https://man.archlinux.org/man/alpm-hooks.5>. pacman's `/usr/share/makepkg/buildenv/lto.sh` and `rust.sh`, and `/etc/makepkg.conf.d/rust.conf`.
- systemd 262, local: systemd.exec(5) (`StateDirectory=` and its mode, ownership by `User=` and `Group=`, `SyslogLevelPrefix=` "Defaults to true", `RemoveIPC=`, `ProtectSystem=`), systemd.service(5) (`TimeoutStartSec=`, `RestartSteps=` and `RestartMaxDelaySec=`, added in 254), systemd-system.conf(5) (`DefaultStandardOutput=journal`, `DefaultStandardError=inherit`, the 90 s start timeout), sysusers.d(5) (`u!`, "Added in version 257"), systemctl(1) (`-q`), udev(7); online at <https://www.freedesktop.org/software/systemd/man/latest/>. systemd's `/usr/share/libalpm/scripts/systemd-hook` and its hooks in `/usr/share/libalpm/hooks/`.
- systemd's source on `main`, `src/udev/udev-event.c` (`update_devnode()`) and `src/udev/udev-node.c` (`udev_node_apply_permissions()` and its `_impl`), <https://github.com/systemd/systemd/blob/main/src/udev/udev-event.c>, <https://github.com/systemd/systemd/blob/main/src/udev/udev-node.c>.
- dbus-daemon(1), local (dbus 1.16): `/usr/share/dbus-1/system.d` for packages, `/etc/dbus-1/system.d` "reserved for the system administrator"; <https://dbus.freedesktop.org/doc/dbus-daemon.1.html>.
- UAPI.9 Linux File System Hierarchy, <https://uapi-group.org/specifications/specs/linux_file_system_hierarchy/>, which file-hierarchy(7) (systemd 262) points to: `/usr/lib/package/` and `/var/lib/package/`.
- The Desktop Entry Specification, file naming and desktop file IDs, <https://specifications.freedesktop.org/desktop-entry/latest/file-naming.html>; the Icon Theme Specification, "Installing Application Icons", <https://specifications.freedesktop.org/icon-theme/latest/>.
- The Cargo Book, Profiles (`lto`, `codegen-units`, the release defaults), <https://doc.rust-lang.org/cargo/reference/profiles.html>.
- The Rust Unstable Book, `cf-protection`, <https://doc.rust-lang.org/unstable-book/compiler-flags/cf-protection.html>.
- namcap 3.6.0's source as installed: `Namcap/rules/elffiles.py` (`elfnoshstk`, `enable = False`), `namcap.py` (no exit status for findings), the `namcap` wrapper, `/usr/share/namcap/namcap-tags`.
- **Unverified:** ARL-02's effect on a real uninstall (no uninstall ran); whether a gtk4 without graphene will ever exist (ARL-03's risk is a guideline's, not an observed break); the package's `check()` inside devtools' own chroot, which only the package test's root stands in for.

**Sub-phase 9 follow-up: all read on 2026-12-07.** The local manual pages and scripts are those of the installed packages: pacman 7.1.0, arch-install-scripts 31, systemd 262, coreutils 9.12, shellcheck 0.11.0, namcap 3.6.0.

- The Arch Wiki, Users and groups, the "Group list" section, <https://wiki.archlinux.org/title/Users_and_groups#Group_list>: "A later removal of a package does not remove the automatically created user/group (UID/GID) again. This is intentional because any files created during its usage would otherwise be left orphaned as a potential security risk." (ARL-09).
- systemd's source on `main`, read again for ARL-02: <https://raw.githubusercontent.com/systemd/systemd/main/src/udev/udev-event.c> (`update_devnode()`) and <https://raw.githubusercontent.com/systemd/systemd/main/src/udev/udev-node.c> (`udev_node_apply_permissions_impl()`: `apply_gid = gid_is_valid(gid) && stats.st_gid != gid`, the mode alike, otherwise "Preserve permissions").
- Linux's source on `master`:
  - <https://raw.githubusercontent.com/torvalds/linux/master/drivers/base/devtmpfs.c>: `devtmpfs_create_node()` sets `GLOBAL_ROOT_UID` and `GLOBAL_ROOT_GID`, and mode 0600 when the device's class gives none;
  - <https://raw.githubusercontent.com/torvalds/linux/master/drivers/hid/hidraw.c>: `hidraw_class` has a name and no `devnode`.
- udev(7), systemd 262, local: `ATTRS{}` "Search the devpath upwards for a device with matching sysfs attribute values. If multiple ATTRS matches are specified, all of them must match on the same device", and trailing whitespace in the values is ignored.
- systemd.exec(5), systemd 262, local: `ProtectSystem=strict`, `ProtectHome=`, `PrivateTmp=` and `RemoveIPC=`, for ARL-09's mitigation.
- stat(1), coreutils 9.12, local: `%G`, the group's name.
- pacman's source on its default branch, `master`:
  - <https://gitlab.archlinux.org/pacman/pacman/-/raw/master/lib/libalpm/util.c>: `_alpm_filecache_setup()` (the first cache folder that exists, or can be made, and can be written; otherwise `/tmp` with the warning; the `TMPDIR` test), `_alpm_filecache_find()` (every cache folder searched), `_alpm_download_dir_setup()`;
  - <https://gitlab.archlinux.org/pacman/pacman/-/raw/master/src/pacman/conf.c> (`setrepeatingoption()`, which splits a value at spaces and adds each; the `CacheDir` default only when none is set);
  - <https://gitlab.archlinux.org/pacman/pacman/-/raw/master/lib/libalpm/dload.c> (the downloads) and <https://gitlab.archlinux.org/pacman/pacman/-/raw/master/src/common/ini.c> (the configuration's parser), read for the same question; the order of the cache folders was then checked with `pacman-conf` itself.
- pacman.conf(5), pacman 7.1.0, local, `CacheDir`: "Multiple cache directories can be specified, and they are tried in the order they are listed in the config file. If a file is not found in any cache directory, it will be downloaded to the first cache directory with write access", and "this is an absolute path, the root path is not automatically prepended"; online at <https://man.archlinux.org/man/pacman.conf.5>.
- pacman-conf(8), pacman 7.1.0, local: it "guarantees that it will return the same configuration values which pacman itself would use"; `--config`; one directive's values; online at <https://man.archlinux.org/man/pacman-conf.8>.
- pacstrap(8), arch-install-scripts 31, local (`-c`, `-C`, `-N`), and the scripts themselves:
  - `/usr/bin/pacstrap`: with `-c`, no `--cachedir`; the configuration copied with `mktemp -t pacman.conf.XXXX`, `DownloadUser` commented out, `--disable-sandbox`; in unshare mode the work in a child `bash`, then `rm "$tmpfile"` last; `error()` on the error output, `msg()` on the standard output; `die` after `error`;
  - `/usr/bin/arch-chroot`: in unshare mode its unshare command last.
  - Online at <https://man.archlinux.org/man/pacstrap.8>.
- `archlinux-keyring`'s install script, as installed: `pacman-key --populate archlinux` after install and upgrade, which prints the "==> ERROR:" line ARL-16's correction ignores.
- **Unverified:** a real uninstall and a real `odc-dev teardown` with ARL-02's fix (system changes, not run); whether ARL-15's `TMPDIR` test and ARL-16's exit status are reported to pacman and arch-install-scripts.

**The license in the System Footprint (Sub-phase 10, 2026-12-16): all read on 2026-12-16.**

- The Arch Wiki, PKGBUILD (oldid 882712, the revision Sub-phase 5 read), the `license` section, <https://wiki.archlinux.org/title/PKGBUILD#license>:
  - "Arch Linux uses SPDX license identifiers. Each license must have a corresponding entry in `/usr/share/licenses/`";
  - "License families like BSD or MIT are, strictly speaking, not a single license and each instance requires a separate license file. In license variable refer to them using a common SPDX identifier (e.g. BSD-3-Clause or MIT), but then provide the corresponding file as if it was a custom license";
  - for a custom license, "The corresponding license text must be placed in directory `/usr/share/licenses/pkgname`", with `install -Dm644 LICENSE -t "${pkgdir}/usr/share/licenses/${pkgname}/"` as the suggested line;
  - the section carries a notice that it should be merged into the package guidelines' Licenses, since "The PKGBUILD format does not enforce a packaging policy".
- The Arch Wiki, Arch package guidelines (oldid 872747, the revision Sub-phase 5 read), <https://wiki.archlinux.org/title/Arch_package_guidelines>:
  - Directories: `/usr/share/licenses/pkg`, "Application licenses";
  - Licenses, "PKGBUILD's license field": "It lists the packaged software's upstream license. It is NOT the license of the package source. The licenses in this field must be in the SPDX license format. See also PKGBUILD#license for more details". The section itself says nothing about installing the file: it sends the reader to the PKGBUILD article;
  - Licenses, "Package sources licenses": the 0BSD of RFC 40 and RFC 52, which is `packaging/arch/LICENSE`'s and isn't installed.
- Both revisions, from the wiki's API: <https://wiki.archlinux.org/api.php?action=query&prop=revisions&titles=Arch_package_guidelines|PKGBUILD&rvprop=ids|timestamp&format=json> (872747 of 2026-05-02, 882712 of 2026-08-05). I read both pages as wikitext, through `index.php?title=…&action=raw`.
- PKGBUILD(5), local, `license (array)`: "This field specifies the license(s) that apply to the package"; it says nothing about a license file. Online at <https://man.archlinux.org/man/PKGBUILD.5>.
- The PKGBUILD's own lines: `license=('MIT')`, and in `package()`, `install -Dm0644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"`.
- **Unverified:** nothing new.
