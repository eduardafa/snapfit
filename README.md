<div align="center">

<img src="docs/images/banner.svg" alt="Snapfit: Rectangle-style window snapping for the COSMIC desktop" width="100%">

<br>

[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-36a9cf)](LICENSE)
![Desktop: COSMIC](https://img.shields.io/badge/desktop-COSMIC-f07f3c)
![Session: Wayland](https://img.shields.io/badge/session-Wayland-8a63e8)
![Made with Rust](https://img.shields.io/badge/made%20with-Rust-dea584)
![Status: early development](https://img.shields.io/badge/status-early%20development-lightgrey)

**Snap any window to halves, thirds, corners and more with one keyboard shortcut,<br>
or by dragging it to a screen edge. Pick every shortcut in a small settings window.**

[Features](#features) · [Install](#install) · [Shortcuts](#default-shortcuts) · [How it works](#how-it-works) · [Development](#development)

</div>

---

## Features

<img src="docs/images/positions.svg" alt="The 18 snap positions: halves, corners, thirds, two thirds, maximize, almost maximize and center" width="100%">

- **24 window actions**: the 18 positions above, plus **Make Larger**, **Make Smaller**,
  **Maximize Height**, **Restore**, and **Next / Previous Display**.
- **Press again to cycle sizes**: repeat Left, Right or Center Half to go ½ → ⅔ → ⅓.
- **Snap areas**: drag a window to any edge or corner, and choose what each of the
  eight areas does.
- **Rectangle-style settings window** with three tabs:
  - **Keyboard Shortcuts:** click a shortcut and press the keys.
  - **Snap Areas:** set each edge and corner.
  - **Settings:** gaps between windows, title-bar double-click, Almost Maximize size, and
    restore all defaults.
- **Panel icon** that shows Snapfit is active, with a quick switch for snapping by
  dragging and a reminder of your main shortcuts.
- **Works with COSMIC, not around it**: it uses COSMIC's own shortcuts and settings, and
  keeps any custom shortcuts you already have.

> [!NOTE]
> Snapfit acts on **floating** windows. When a workspace is in tiling mode, COSMIC's
> tiling arranges the windows instead.

## Install

Snapfit needs a modified COSMIC compositor, because on Wayland only the compositor can
move other apps' windows. You build it as a package that replaces Pop!_OS's
`cosmic-comp` package, and you can switch back to the stock one at any time.

**Tested on:** Pop!_OS 24.04 with COSMIC 1.12 on Wayland.

### 1. Get the tools and the code

Install Rust and the build dependencies:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install cmake just pkg-config libegl1-mesa-dev libfontconfig-dev libgbm-dev \
  libinput-dev libpixman-1-dev libseat-dev libsystemd-dev libudev-dev libwayland-dev \
  libxcb1-dev libxkbcommon-dev libdisplay-info-dev
```

Clone the three repositories side by side:

```sh
mkdir snapfit-workspace && cd snapfit-workspace
git clone https://github.com/eduardafa/snapfit.git app
git clone -b rectangle-snapping https://github.com/eduardafa/cosmic-comp.git
git clone -b rectangle-snapping https://github.com/eduardafa/cosmic-settings-daemon.git
```

### 2. Update COSMIC

The compositor is built from current COSMIC code, so bring the rest of the desktop up to
date first:

```sh
sudo apt update && sudo apt full-upgrade
```

### 3. Build and install the compositor

```sh
app/packaging/build-cosmic-comp-deb.sh        # about 10 minutes; prints the .deb path
sudo apt install ./cosmic-comp/target/deb/cosmic-comp_*_amd64.deb
sudo apt-mark hold cosmic-comp                # keeps updates from replacing it
```

Then **log out and back in**.

### 4. Install the app and the panel icon

```sh
cd app && just install
```

This installs for your user only, in `~/.local`, so it needs no `sudo`.

### 5. Finish setting up

1. Add the panel icon: **COSMIC Settings → Desktop → Panel → Configure panel applets →
   Add applet → Snapfit**.
2. Open **Snapfit** from the app launcher, go to **Settings**, and click **Restore** to set
   up the default shortcuts.
3. Try **Ctrl + Alt + ←** on any window. Press it again for ⅔, and again for ⅓.

### Updating

Pull the three repositories, then repeat steps 3 and 4. A held package has to be
unheld before apt replaces it:

```sh
sudo apt-mark unhold cosmic-comp
sudo apt install ./cosmic-comp/target/deb/cosmic-comp_*_amd64.deb
sudo apt-mark hold cosmic-comp
```

### Uninstalling

```sh
cd app && just uninstall                                  # the app and panel icon
sudo apt-mark unhold cosmic-comp
apt-cache policy cosmic-comp                              # shows Pop!_OS's version
sudo apt install --allow-downgrades cosmic-comp=<that version>
```

Then log out and back in.

> [!TIP]
> If the desktop ever fails to start, press **Ctrl + Alt + F3**, log in, run the last
> three commands above, and reboot.

## Default shortcuts

These follow [Rectangle](https://rectangleapp.com)'s defaults, with **Alt** in place of
**Option** and **Super** in place of **Command**. On an Apple keyboard, Alt *is* the
Option key. Change any of them in the **Keyboard Shortcuts** tab.

| Action | Shortcut | | Action | Shortcut |
|---|---|---|---|---|
| Left Half | `Ctrl` `Alt` `←` | | First Third | `Ctrl` `Alt` `D` |
| Right Half | `Ctrl` `Alt` `→` | | Center Third | `Ctrl` `Alt` `F` |
| Top Half | `Ctrl` `Alt` `↑` | | Last Third | `Ctrl` `Alt` `G` |
| Bottom Half | `Ctrl` `Alt` `↓` | | First Two Thirds | `Ctrl` `Alt` `E` |
| Center Half | not set | | Center Two Thirds | `Ctrl` `Alt` `R` |
| Top Left | `Ctrl` `Alt` `U` | | Last Two Thirds | `Ctrl` `Alt` `T` |
| Top Right | `Ctrl` `Alt` `I` | | Maximize | `Ctrl` `Alt` `Enter` |
| Bottom Left | `Ctrl` `Alt` `J` | | Almost Maximize | not set |
| Bottom Right | `Ctrl` `Alt` `K` | | Maximize Height | `Ctrl` `Alt` `Shift` `↑` |
| Next Display | `Super` `Ctrl` `Alt` `→` | | Make Smaller | `Ctrl` `Alt` `-` |
| Previous Display | `Super` `Ctrl` `Alt` `←` | | Make Larger | `Ctrl` `Alt` `=` |
| | | | Center | `Ctrl` `Alt` `C` |
| | | | Restore | `Ctrl` `Alt` `Backspace` |

**Snap areas** (when dragging): corners make quarters, the left and right edges make
halves, the top edge maximizes, and the bottom edge makes the bottom half. You can change
each one in the **Snap Areas** tab.

## How it works

```mermaid
flowchart LR
    A["Snapfit app<br/>and panel icon"] -- "shortcuts" --> S[("COSMIC shortcuts<br/>config")]
    A -- "snap areas, settings" --> C[("COSMIC compositor<br/>config")]
    S --> K["cosmic-comp<br/>(patched)"]
    C --> K
    K -- "moves and resizes" --> W["your windows"]
```

On Wayland, apps can't move each other's windows, and COSMIC's protocols don't offer a
way to set a window's size and position. So the snapping lives in the compositor, and
Snapfit is three parts:

| Part | Repository | What it adds |
|---|---|---|
| Compositor | [eduardafa/cosmic-comp](https://github.com/eduardafa/cosmic-comp/tree/rectangle-snapping) | The snap positions, size cycling, window adjustments, configurable snap areas and the `snapping` settings |
| Shortcut actions | [eduardafa/cosmic-settings-daemon](https://github.com/eduardafa/cosmic-settings-daemon/tree/rectangle-snapping) | The `SnapWindow` and `AdjustWindow` shortcut actions |
| App and panel icon | this repository | The settings window and the panel applet |

The app writes to the same settings files COSMIC uses, and the compositor watches them,
so changes apply immediately, with no restart.

## Development

The three repositories must sit side by side, as in [step 1](#1-get-the-tools-and-the-code).

```sh
(cd cosmic-comp && cargo build)
(cd app && cargo build && cargo test)
app/dev/run-nested.sh
```

`dev/run-nested.sh` runs the patched compositor **in a window inside your current
session**, with a terminal and Snapfit inside it. It uses `app/dev/config` in place of
`~/.config`, so you can try changes without touching your real desktop or logging out.
See [`dev/README.md`](dev/README.md).

Compositor changes need a new package and a log-out to reach the real desktop. Changes
to the app only need `just install` and reopening Snapfit.

## Status

Snapfit is in early development, and the plan is to offer the compositor changes to
COSMIC upstream. Until then:

- the compositor has to be built from source and held back from updates;
- **Next / Previous Display** use COSMIC's "move to the display on the right or left";
- the title-bar double-click setting only covers windows that use COSMIC's own title
  bars.

## Acknowledgements

Inspired by [Rectangle](https://github.com/rxhanson/Rectangle) for macOS. Snapfit is an
independent project, not affiliated with Rectangle or System76.

## License

[GPL-3.0-only](LICENSE), like COSMIC's compositor.
