# OpenDeepCool

OpenDeepCool drives the 14×14 display of the **DeepCool LP360** AIO cooler on **Arch Linux** and on Arch-based distributions that use systemd. It replaces DeepCool's Windows-only DeepCreative app: a system service shows your CPU, GPU and RAM readings, or the music you play, on the cooler from boot, and a settings app chooses what it shows.

![The settings app: a live preview of the cooler on the left, and every display mode as a live tile on the right](docs/screenshots/display.png)

> **Not affiliated with DeepCool.** "DeepCool", "LP360" and "DeepCreative" are trademarks of their respective owners. OpenDeepCool contains no DeepCool code, firmware or documents.

## Status: alpha

- **OpenDeepCool is in alpha.** `0.1.0` is a GitHub pre-release, meant first for the developer's own PC, so expect bugs, and please [report them](#reporting-a-bug). The alpha lasts at least a month, until every bug found in it is fixed. If you'd rather wait, the beta (`0.9.z`) comes next. The [changelog](CHANGELOG.md) lists what each release holds.
- **Built with AI.** OpenDeepCool is written with AI coding agents (Claude Code), following a written plan and the developer's decisions.
- **Thoroughly tested.**
  - Every code change runs the automated tests before it is committed, and again on GitHub. They draw every display mode in every rotation and unit and check each picture dot by dot, against what DeepCreative itself sends to the cooler wherever OpenDeepCool draws the same.
  - End-to-end tests drive a real LP360, unattended, before each change to what the cooler shows.
  - The package is installed, upgraded and removed in a throwaway Arch system, to prove it leaves nothing behind.

  Real-hardware tests have run on one PC so far, so reports from other PCs are very welcome.

## What it does

- **25 display modes**, in four groups:

  | Group | What the cooler shows |
  |---|---|
  | Load | CPU, GPU or RAM usage in %, one reading or two |
  | Temperature | CPU or GPU temperature in °C or °F, one or both |
  | Power | CPU or GPU power in W, one or both |
  | Music | the sound your PC plays as a 14-column spectrum with falling peak dots: full screen, under a reading, or under one of three animations (Lub-dub, Coffee break, Cat tail); the animations alone; and the Dancer, who dances to the bass |

- **The picture turns** in quarter turns, to suit how the cooler is mounted.
- **Every value is shown in full**, up to 9999. One that doesn't fit (100 or more) scrolls by itself, and a reading the PC can't give shows as dashes.
- **The display service**, once turned on, starts at boot, before anyone logs in, with the same settings for every user.
- **The settings app** shows a live preview of the cooler and applies every change at once. It follows the current Omarchy theme live; elsewhere it uses its own dark or light theme.

It shows only the cooler's display. It controls no fans, pump or lighting (use OpenRGB for lighting), has no brightness setting, and has no image editor (DeepCreative's Creative Mode).

## What you need

- **A DeepCool LP360**, its display cable on one of the motherboard's internal USB 2.0 headers.
- **Arch Linux or an Arch-based distribution with systemd.** Distributions without systemd (Artix, Obarun and others) can't run it yet; supporting them is planned for a future version.
- **PipeWire**, for the Music modes. The package installs it; on a system that runs only PulseAudio, the spectrum stays silent.
- **A polkit authentication agent**, for the Start at boot switch. GNOME, KDE, Xfce, LXQt, MATE, Cinnamon and Hyprland have one; on another window manager [install one](https://wiki.archlinux.org/title/Polkit#Authentication_agents), or turn OpenDeepCool on from a terminal.
- **Unprivileged user namespaces**, for the sound helper. Arch's kernels allow them, except `linux-hardened` ([Troubleshooting](#troubleshooting)).

OpenDeepCool finds the CPU and GPU sensors itself and loads no kernel driver: a reading whose driver isn't loaded disables the modes that need it, and the app says why. Only one PC's sensors have been tested on real hardware; the other drivers are tested against simulated sensor files. NVIDIA GPUs are untested on real hardware, including NVIDIA's NVML library inside the service's sandbox.

## Install

OpenDeepCool is built from source with `makepkg`. It builds the release's signed tag, runs the tests first (a few minutes), and installs the package with what it needs: GTK 4, PipeWire's tools, polkit and the rest. `nvidia-utils` is optional, for NVIDIA GPUs.

```sh
git clone https://github.com/dtmarangoni/OpenDeepCool.git
cd OpenDeepCool/packaging/arch
gpg --import keys/pgp/0F452D13C45030C56686E52FCBCEF9A55159C831.asc
makepkg -si
```

**The release key.** `gpg --import` adds the key that signs every release, and makepkg refuses a release it didn't sign. Its full fingerprint is `0F452D13C45030C56686E52FCBCEF9A55159C831`. To compare it with the key the project's GitHub account publishes, run `curl -s https://github.com/dtmarangoni.gpg | gpg --show-keys`, which prints its fingerprint without importing it. A keyserver works too, by the full fingerprint only (`gpg --recv-keys 0F452D13C45030C56686E52FCBCEF9A55159C831`), because a keyserver checks no one's identity.

**From the AUR**, from `v1.0.0`: `yay -S opendeepcool`, or any AUR helper, with the same key in your keyring.

## Turn it on and off

Installing turns nothing on. Turn OpenDeepCool on with the **Start at boot** switch in the settings app, which asks for your password, or from a terminal:

```sh
sudo systemctl enable --now opendeepcool.service
sudo systemctl --global enable opendeepcool-audio.service
systemctl --user start opendeepcool-audio.service
```

Turn it off with the same switch, or:

```sh
sudo systemctl disable --now opendeepcool.service
sudo systemctl --global disable opendeepcool-audio.service
```

## Using the settings app

Open **OpenDeepCool** from your app launcher, or run `opendeepcool`. Each change shows on the cooler and in the preview at once, and is kept for the whole PC.

- **Display** (the page it opens on): click a tile to show that mode. Each tile is drawn live, as the cooler would show it. The refresh button (F5) takes fresh readings and restarts the picture.
- **Configuration** (the gear, or Ctrl+,):
  - **Theme**: follow the system's theme, or use OpenDeepCool's own: dark or light, opaque, transparent or glassy, with sharp or rounded corners.
  - **Display**: the rotation, °C or °F, and, on a PC with more than one GPU, which GPU the readings come from (Automatic by default).
  - **Music**: peak dots on or off, and how fast the bars and the peak dots fall.
  - **Startup**: the Start at boot switch.
- **Under the preview**, the status says whether the cooler is connected and the service runs, and, in a Music mode, whether sound comes in.

![The Configuration page: the Theme, Display, Music and Startup settings](docs/screenshots/configuration.png)

Good to know:

- The settings are the same for every user, and only the user at the PC can see or change them: in a remote or inactive session the app shows only a message.
- The Music modes take the sound of the session at the PC, only while a Music mode is shown. Before anyone logs in, the spectrum is silent.
- After the PC sleeps, the cooler shows the saved mode again by itself.
- **Use system theme** follows only Omarchy's themes for now. On other desktops it follows the desktop's dark or light preference, where the desktop gives one.
- Keys: Ctrl+, opens Configuration, Escape or Alt+Left goes back, F5 or Ctrl+R refreshes, Ctrl+W or Ctrl+Q closes.

## Upgrade

In your clone, with the release key still in your keyring:

```sh
cd OpenDeepCool
git pull
cd packaging/arch
makepkg -si
```

The display service and the sound helper restart on the new version by themselves. Reopen the settings app if it was open.

## Uninstall

```sh
sudo pacman -R opendeepcool
```

This removes everything OpenDeepCool installed or made: its files, its system account and group, the links that turn it on, its saved settings, and any file an administrator made under its names in `/etc` and `/run`. OpenDeepCool never writes to your home folder.

What stays, because it isn't OpenDeepCool's to delete:

- the journal's lines, and any core dump of a crashed OpenDeepCool program, until systemd cleans them up (core dumps after two weeks, by default);
- pacman's log and cache;
- the account files' backups (`/etc/passwd-`, `/etc/group-`, `/etc/shadow-`, `/etc/gshadow-`), which keep the `opendeepcool` lines until the next change to any account;
- the release key in your keyring: `gpg --delete-keys 0F452D13C45030C56686E52FCBCEF9A55159C831` removes it.

## Installed on your system

The package installs its programs in `/usr/bin` and `/usr/lib/opendeepcool/`, three systemd units, a system account and group `opendeepcool`, a udev rule, D-Bus and polkit files, a pacman hook, a launcher entry and an icon. It keeps its settings in `/var/lib/opendeepcool/`. The exact list is [packaging/FILES.md](packaging/FILES.md).

<details>
<summary>Every file and change, and what the uninstall removes</summary>

**Installed by the package**, owned by root, and removed by `pacman -R`:

| Path | What it is |
|---|---|
| `/usr/bin/opendeepcool` | the settings app |
| `/usr/lib/opendeepcool/` | the folder for the programs users don't run themselves |
| `/usr/lib/opendeepcool/opendeepcoold` | the display service |
| `/usr/lib/opendeepcool/opendeepcool-audio` | the sound helper, run in each user's session |
| `/usr/lib/opendeepcool/odc-gpu-rank` | a one-shot helper that asks each GPU's driver for its kind |
| `/usr/lib/opendeepcool/opendeepcool-boot` | the Start at boot switch's root program |
| `/usr/lib/systemd/system/opendeepcool.service` | the display service's unit |
| `/usr/lib/systemd/system/opendeepcool-gpu-rank.service` | the GPU helper's unit |
| `/usr/lib/systemd/user/opendeepcool-audio.service` | the sound helper's user unit |
| `/usr/lib/sysusers.d/opendeepcool.conf` | the locked system account and group `opendeepcool` that the service runs as |
| `/usr/lib/udev/rules.d/70-opendeepcool.rules` | gives that group the cooler's device and read access to the CPU's power counters |
| `/usr/share/dbus-1/system.d/io.github.dtmarangoni.OpenDeepCool1.conf` | lets the service own its D-Bus name |
| `/usr/share/polkit-1/actions/io.github.dtmarangoni.OpenDeepCool1.policy` | the actions polkit checks before the service takes a change |
| `/usr/share/applications/io.github.dtmarangoni.OpenDeepCool.desktop` | the launcher entry |
| `/usr/share/icons/hicolor/scalable/apps/io.github.dtmarangoni.OpenDeepCool.svg` | the icon |
| `/usr/share/libalpm/hooks/opendeepcool-restart.hook` | restarts a running service on the new program after an upgrade |
| `/usr/share/licenses/opendeepcool/` | the license folder |
| `/usr/share/licenses/opendeepcool/LICENSE` | the MIT license |

The system account and group `opendeepcool` are created by systemd's sysusers hook when the package is installed, and deleted by the uninstall.

**Made when you turn it on**, removed by the uninstall:

| Path | What it is |
|---|---|
| `/etc/systemd/system/multi-user.target.wants/opendeepcool.service` → `/usr/lib/systemd/system/opendeepcool.service` | starts the service at boot |
| `/etc/systemd/user/default.target.wants/opendeepcool-audio.service` → `/usr/lib/systemd/user/opendeepcool-audio.service` | starts the sound helper at each login |

**Made while it runs**, removed by the uninstall:

| Path | What it is |
|---|---|
| `/var/lib/opendeepcool/` (opendeepcool:opendeepcool, 0700), with `settings.toml` and `gpu-rank.json` | your settings and each GPU's kind |

It also changes two things through the udev rule: the cooler's device node gets the group `opendeepcool` and mode 0660, and each CPU package's `energy_uj` power counter gets that group's read access. Reloading udev can't take either back, so the uninstall does it before it deletes the group: the node goes back to the kernel's `root:root` and mode 0600, and each counter's group back to root without its read access. A node that an administrator's own udev rule gave another group stays as it is.

**Made by an administrator under OpenDeepCool's names.** pacman never deletes a file it didn't install, but these are read in front of, or beside, the package's own files, so one left behind would change the next install. The uninstall deletes them; each lives in `/etc`, or in `/run` for the current boot:

| Path | What it is |
|---|---|
| `/etc/systemd/system/<unit>`, `<unit>.d/` and `/etc/systemd/system.control/<unit>.d/`, for each of the two system units; the same under `/run/systemd/` | a unit copy, a mask or a drop-in from `systemctl edit`, `set-property` or `mask` |
| `/etc/systemd/user/opendeepcool-audio.service` and `opendeepcool-audio.service.d/`; the same under `/run/systemd/user/` | the same for the sound helper |
| `/etc/sysusers.d/opendeepcool.conf`, `/etc/udev/rules.d/70-opendeepcool.rules`, `/etc/polkit-1/actions/io.github.dtmarangoni.OpenDeepCool1.policy`; the same three under `/run` | a file that overrides the package's, or masks it |
| `/etc/dbus-1/system.d/io.github.dtmarangoni.OpenDeepCool1.conf`, `/etc/pacman.d/hooks/opendeepcool-restart.hook` | likewise |

</details>

## Troubleshooting

`journalctl -u opendeepcool` shows what the display service did, and why.

- **"Cooler not connected".** Check the display's USB cable. Changes are still saved, and the cooler shows them when it's back.
- **"Cooler: no access".** The cooler is plugged in, but the udev rule that gives the service access isn't applied yet. Restart the PC; if that doesn't help, reinstall OpenDeepCool.
- **A mode is greyed out ("Unavailable").** A reading it needs isn't available on this PC. The reason is under the group's heading.
- **Music shows a silent spectrum.** Run `systemctl --user status opendeepcool-audio`. If it shows `status=217/USER` and "Failed to set up user namespacing", unprivileged user namespaces are off, as on `linux-hardened`. `sudo sysctl kernel.unprivileged_userns_clone=1` turns them on (a file in `/etc/sysctl.d/` keeps it), but that lets every user create user namespaces, which `linux-hardened` turns off on purpose, so it is your choice. The display service doesn't need it.
- **Start at boot doesn't change.** The note under the switch says why: the password wasn't accepted, or no password dialog could open, because no polkit agent runs in your session. Install an agent, or use the [terminal commands](#turn-it-on-and-off).

## Reporting a bug

Report every bug, crash or wrong reading as an issue at <https://github.com/dtmarangoni/OpenDeepCool/issues>. You need a GitHub account, nothing else. Search the existing issues first, and open one issue per problem.

**A security problem** goes privately instead, so it isn't public before a fix exists: use **Report a vulnerability** on the repository's [security advisories page](https://github.com/dtmarangoni/OpenDeepCool/security/advisories).

Put in it:

1. **What happened, and what you expected.** List the steps that make it happen, and say whether it happens every time.
2. **What was on.** Name the mode, as the caption under the preview names it (for example "Temperature · CPU + GPU"), and any setting you changed. Describe what the cooler showed, and add a screenshot of the app if it helps.
3. **Your CPU and GPU**, if a reading is wrong or missing.
4. **The output of `opendeepcool --report`**, pasted whole. It holds the version, your distribution and kernel, the state of OpenDeepCool's services, their recent journal lines and warnings, and any crash of its programs. It sends nothing, and works even when the service has crashed. It leaves out your host name, machine ID, account name and home folder; read it before you post it, and remove anything you'd rather not share. For the service's lines your account must be in the `systemd-journal`, `adm` or `wheel` group; where it isn't, the report says what to do.

Don't attach a core dump or the output of `coredumpctl info`: they hold your program's memory, account name, host name and machine ID. There is nothing for you to rebuild or debug: the report is enough.

Each confirmed bug gets a test that reproduces it and a fix, and the fix ships in the next release, listed in the [changelog](CHANGELOG.md).

## License

OpenDeepCool is free software under the [MIT license](LICENSE).

## Development

Building from source, the tests and the project's documents: [docs/development.md](docs/development.md).
