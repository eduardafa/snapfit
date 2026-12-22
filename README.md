<div align="center">

<img src="docs/images/banner.svg" alt="Snapfit: Rectangle-style window snapping for the COSMIC desktop" width="100%">

[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-36a9cf)](LICENSE)
![Desktop: COSMIC](https://img.shields.io/badge/desktop-COSMIC-f07f3c)
![Status: early development](https://img.shields.io/badge/status-early%20development-lightgrey)

</div>

Snap windows to halves, thirds, corners and more with a shortcut or by dragging them to a
screen edge. Like [Rectangle](https://rectangleapp.com) for macOS, for COSMIC on Linux.

<img src="docs/images/positions.svg" alt="The 18 snap positions" width="100%">

- **24 actions**: the positions above, plus Larger, Smaller, Maximize Height, Restore and
  Next / Previous Display
- **Press again to cycle**: Left, Right and Center Half go ½ → ⅔ → ⅓
- **Snap areas**: choose what each edge and corner does when you drag a window there
- **Settings window and panel icon** to change shortcuts, gaps and more

<img src="docs/images/shortcuts.png" alt="Keyboard Shortcuts tab" width="100%">

<p>
<img src="docs/images/snap-areas.png" alt="Snap Areas tab" width="49%">
<img src="docs/images/settings.png" alt="Settings tab" width="49%">
</p>

## Install

For **Pop!_OS 24.04** (64-bit) with **COSMIC 1.12**. Download both `.deb` files from the
[latest release](https://github.com/eduardafa/snapfit/releases/latest), then in that folder:

```sh
sudo apt update && sudo apt full-upgrade     # bring COSMIC up to date first
sudo apt install ./cosmic-comp_*_amd64.deb ./snapfit_*_amd64.deb
sudo apt-mark hold cosmic-comp               # keep Pop!_OS updates from replacing it
```

Then log out and back in, add the panel icon in **COSMIC Settings → Desktop → Panel →
Configure panel applets → Add applet → Snapfit**, and click **Settings → Restore** in
Snapfit to set up the shortcuts.

Snapfit replaces COSMIC's compositor with a patched build, since only the compositor can
move windows on Wayland. **To uninstall:**

```sh
sudo apt remove snapfit
sudo apt-mark unhold cosmic-comp
sudo apt install --allow-downgrades cosmic-comp=<version from: apt-cache policy cosmic-comp>
```

<details>
<summary>Build from source instead</summary>

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install cmake just pkg-config libegl1-mesa-dev libfontconfig-dev libgbm-dev \
  libinput-dev libpixman-1-dev libseat-dev libsystemd-dev libudev-dev libwayland-dev \
  libxcb1-dev libxkbcommon-dev libdisplay-info-dev
git clone https://github.com/eduardafa/snapfit.git app
git clone -b rectangle-snapping https://github.com/eduardafa/cosmic-comp.git
git clone -b rectangle-snapping https://github.com/eduardafa/cosmic-settings-daemon.git
app/packaging/build-cosmic-comp-deb.sh    # prints the compositor .deb
app/packaging/build-snapfit-deb.sh        # prints the app .deb
```

Then install the two `.deb` files as above.

</details>

## Default shortcuts

Rectangle's layout, with **Alt** for Option and **Super** for Command. Change them in the app.

| Halves and corners | | Thirds | | Size |  |
|---|---|---|---|---|---|
| `Ctrl Alt ←` `→` `↑` `↓` | Halves | `Ctrl Alt D` `F` `G` | Thirds | `Ctrl Alt Enter` | Maximize |
| `Ctrl Alt U` `I` `J` `K` | Corners | `Ctrl Alt E` `R` `T` | Two thirds | `Ctrl Alt -` `=` | Smaller / Larger |
| `Super Ctrl Alt ←` `→` | Display | | | `Ctrl Alt C` | Center |
| | | | | `Ctrl Alt Backspace` | Restore |

## How it works

The [patched compositor](https://github.com/eduardafa/cosmic-comp/tree/rectangle-snapping)
does the snapping, [cosmic-settings-daemon](https://github.com/eduardafa/cosmic-settings-daemon/tree/rectangle-snapping)
defines the new shortcut actions, and this app edits COSMIC's settings, which apply
immediately. To try changes without touching your desktop, see [`dev/`](dev/README.md).

Not affiliated with Rectangle or System76. Licensed under [GPL-3.0](LICENSE).
