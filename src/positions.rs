// SPDX-License-Identifier: GPL-3.0-only

//! The snap positions shown in the app, grouped like Rectangle's preferences.

use cosmic_settings_config::shortcuts::action::SnapPosition;

pub struct Group {
    pub title: &'static str,
    pub positions: &'static [SnapPosition],
}

pub const GROUPS: &[Group] = &[
    Group {
        title: "Halves",
        positions: &[
            SnapPosition::LeftHalf,
            SnapPosition::RightHalf,
            SnapPosition::TopHalf,
            SnapPosition::BottomHalf,
        ],
    },
    Group {
        title: "Quarters",
        positions: &[
            SnapPosition::TopLeft,
            SnapPosition::TopRight,
            SnapPosition::BottomLeft,
            SnapPosition::BottomRight,
        ],
    },
    Group {
        title: "Thirds",
        positions: &[
            SnapPosition::LeftThird,
            SnapPosition::CenterThird,
            SnapPosition::RightThird,
            SnapPosition::LeftTwoThirds,
            SnapPosition::RightTwoThirds,
        ],
    },
    Group {
        title: "Other",
        positions: &[SnapPosition::Center],
    },
];

pub fn label(position: SnapPosition) -> &'static str {
    match position {
        SnapPosition::LeftHalf => "Left Half",
        SnapPosition::RightHalf => "Right Half",
        SnapPosition::TopHalf => "Top Half",
        SnapPosition::BottomHalf => "Bottom Half",
        SnapPosition::TopLeft => "Top Left",
        SnapPosition::TopRight => "Top Right",
        SnapPosition::BottomLeft => "Bottom Left",
        SnapPosition::BottomRight => "Bottom Right",
        SnapPosition::LeftThird => "Left Third",
        SnapPosition::CenterThird => "Center Third",
        SnapPosition::RightThird => "Right Third",
        SnapPosition::LeftTwoThirds => "Left Two Thirds",
        SnapPosition::RightTwoThirds => "Right Two Thirds",
        SnapPosition::Center => "Center",
    }
}

/// The highlighted area of the preview icon, as `(x, y, width, height)` in
/// sixths of the screen.
pub fn preview_area(position: SnapPosition) -> (u16, u16, u16, u16) {
    match position {
        SnapPosition::LeftHalf => (0, 0, 3, 6),
        SnapPosition::RightHalf => (3, 0, 3, 6),
        SnapPosition::TopHalf => (0, 0, 6, 3),
        SnapPosition::BottomHalf => (0, 3, 6, 3),
        SnapPosition::TopLeft => (0, 0, 3, 3),
        SnapPosition::TopRight => (3, 0, 3, 3),
        SnapPosition::BottomLeft => (0, 3, 3, 3),
        SnapPosition::BottomRight => (3, 3, 3, 3),
        SnapPosition::LeftThird => (0, 0, 2, 6),
        SnapPosition::CenterThird => (2, 0, 2, 6),
        SnapPosition::RightThird => (4, 0, 2, 6),
        SnapPosition::LeftTwoThirds => (0, 0, 4, 6),
        SnapPosition::RightTwoThirds => (2, 0, 4, 6),
        SnapPosition::Center => (1, 1, 4, 4),
    }
}

/// Rectangle's default layout, with Ctrl+Alt standing in for Ctrl+Option.
pub fn default_binding(position: SnapPosition) -> &'static str {
    match position {
        SnapPosition::LeftHalf => "Ctrl+Alt+Left",
        SnapPosition::RightHalf => "Ctrl+Alt+Right",
        SnapPosition::TopHalf => "Ctrl+Alt+Up",
        SnapPosition::BottomHalf => "Ctrl+Alt+Down",
        SnapPosition::TopLeft => "Ctrl+Alt+u",
        SnapPosition::TopRight => "Ctrl+Alt+i",
        SnapPosition::BottomLeft => "Ctrl+Alt+j",
        SnapPosition::BottomRight => "Ctrl+Alt+k",
        SnapPosition::LeftThird => "Ctrl+Alt+d",
        SnapPosition::CenterThird => "Ctrl+Alt+f",
        SnapPosition::RightThird => "Ctrl+Alt+g",
        SnapPosition::LeftTwoThirds => "Ctrl+Alt+e",
        SnapPosition::RightTwoThirds => "Ctrl+Alt+t",
        SnapPosition::Center => "Ctrl+Alt+c",
    }
}

pub fn all() -> impl Iterator<Item = SnapPosition> {
    GROUPS.iter().flat_map(|group| group.positions.iter().copied())
}
