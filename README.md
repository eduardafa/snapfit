# Cosmic Snap

Rectangle-style window snapping for the [COSMIC](https://system76.com/cosmic) desktop on Linux.

Snap the focused window to halves, quarters, thirds, two thirds, or the center with keyboard
shortcuts, and pick those shortcuts in a small preferences window.

## How it works

On Wayland, only the compositor can move other apps' windows, so the snapping lives in
COSMIC's compositor. This project has three parts:

| Part | Repo | What it adds |
|---|---|---|
| Compositor | [eduardafa/cosmic-comp](https://github.com/eduardafa/cosmic-comp) (`rectangle-snapping`) | Thirds, two thirds and center, and a `SnapWindow` shortcut action |
| Shortcut config | [eduardafa/cosmic-settings-daemon](https://github.com/eduardafa/cosmic-settings-daemon) (`rectangle-snapping`) | The `SnapWindow(...)` action and its positions |
| This app | here | The preferences window for choosing shortcuts |

The app saves to COSMIC's own custom shortcuts config, which the compositor applies right away.
Your other custom shortcuts are kept.

## Default shortcuts

Rectangle's layout, with Ctrl+Alt in place of Ctrl+Option (Alt is the Option key on Apple keyboards):

| Keys | Position |
|---|---|
| Ctrl+Alt + ← → ↑ ↓ | Halves |
| Ctrl+Alt + U / I / J / K | Quarters |
| Ctrl+Alt + D / F / G | Left, center, right third |
| Ctrl+Alt + E / T | Left or right two thirds |
| Ctrl+Alt + C | Center |

## Install

1. Install the patched compositor (see [Status](#status)); without it the shortcuts do nothing.
2. Install the app for your user, with its launcher entry and icon:

   ```
   just install
   ```

   Cosmic Snap then shows up in the app launcher. `just uninstall` removes it.

## Development

Clone the three repos side by side, with the two forks on their `rectangle-snapping` branch:

```
cosmic-snap/
├── app/                      # this repo
├── cosmic-comp/              # eduardafa/cosmic-comp
└── cosmic-settings-daemon/   # eduardafa/cosmic-settings-daemon
```

Build `cosmic-comp` and `app` with `cargo build`, then run `app/dev/run-nested.sh`.
It starts the patched compositor in a window inside your current session, with a terminal
and this app inside it, using `app/dev/config` instead of `~/.config`. See `dev/README.md`.

## Status

Early development. It needs the patched compositor, which is not packaged yet.
Snapping applies to floating windows (tiling mode off).

## License

GPL-3.0-only, like cosmic-comp.
