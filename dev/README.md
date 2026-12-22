# Dev tools

- `run-nested.sh`: runs the locally built compositor in a window, with a terminal inside.
  Uses `dev/config` as its config folder, so the real desktop config is untouched.
  It copies your keyboard layout in from `~/.config` each time it starts.

## Changing the snap shortcuts

Edit this file (the test compositor picks up changes while it runs):

    dev/config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/custom

Each line is one shortcut:

    (modifiers: [Ctrl, Alt], key: "d"): SnapWindow(LeftThird),

- `modifiers`: any of `Ctrl`, `Alt`, `Shift`, `Super`.
  On an Apple keyboard, Option is `Alt` and Command is `Super`.
  Shortcuts with `Super` are caught by the real desktop before they reach the test window,
  so avoid `Super` while testing nested.
- `key`: a letter like `"d"`, or a key name like `"Left"`, `"Right"`, `"Up"`, `"Down"`, `"Return"`.
- Positions: `LeftHalf`, `RightHalf`, `TopHalf`, `BottomHalf`,
  `TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`,
  `LeftThird`, `CenterThird`, `RightThird`, `LeftTwoThirds`, `RightTwoThirds`, `Center`.

Keep the `{` `}` around the list and the comma at the end of each line.

## Screenshots

`just screenshots` opens Snapfit for a few seconds, photographs each tab with the default
settings, and saves them to `docs/images/`. Your own settings are not changed.
