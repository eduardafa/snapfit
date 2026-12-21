// SPDX-License-Identifier: GPL-3.0-only

//! The window actions shown in the Shortcuts tab, laid out like Rectangle's.

use cosmic_settings_config::shortcuts::Action;
use cosmic_settings_config::shortcuts::action::{Direction, SnapPosition, WindowAdjustment};

/// How a row's icon is drawn.
#[derive(Clone, Copy)]
pub enum Icon {
    /// A small screen with this area lit, as `(x, y, width, height)` in
    /// twelfths of the screen.
    Area(u16, u16, u16, u16),
    /// A themed symbolic icon
    Named(&'static str),
}

pub struct Item {
    pub label: &'static str,
    pub action: Action,
    pub icon: Icon,
    /// Rectangle's default, with Ctrl+Alt for Ctrl+Option and Super for Command
    pub default_binding: Option<&'static str>,
}

pub struct Group {
    pub items: Vec<Item>,
}

fn snap(
    label: &'static str,
    position: SnapPosition,
    icon: Icon,
    key: Option<&'static str>,
) -> Item {
    Item {
        label,
        action: Action::SnapWindow(position),
        icon,
        default_binding: key,
    }
}

fn adjust(
    label: &'static str,
    adjustment: WindowAdjustment,
    icon: Icon,
    key: Option<&'static str>,
) -> Item {
    Item {
        label,
        action: Action::AdjustWindow(adjustment),
        icon,
        default_binding: key,
    }
}

/// The two columns of the Shortcuts tab, each a list of groups.
pub fn columns() -> [Vec<Group>; 2] {
    use Icon::Area;
    use SnapPosition as P;
    use WindowAdjustment as A;
    [
        vec![
            Group {
                items: vec![
                    snap(
                        "Left Half",
                        P::LeftHalf,
                        Area(0, 0, 6, 12),
                        Some("Ctrl+Alt+Left"),
                    ),
                    snap(
                        "Right Half",
                        P::RightHalf,
                        Area(6, 0, 6, 12),
                        Some("Ctrl+Alt+Right"),
                    ),
                    snap("Center Half", P::CenterHalf, Area(3, 0, 6, 12), None),
                    snap(
                        "Top Half",
                        P::TopHalf,
                        Area(0, 0, 12, 6),
                        Some("Ctrl+Alt+Up"),
                    ),
                    snap(
                        "Bottom Half",
                        P::BottomHalf,
                        Area(0, 6, 12, 6),
                        Some("Ctrl+Alt+Down"),
                    ),
                ],
            },
            Group {
                items: vec![
                    snap("Top Left", P::TopLeft, Area(0, 0, 6, 6), Some("Ctrl+Alt+u")),
                    snap(
                        "Top Right",
                        P::TopRight,
                        Area(6, 0, 6, 6),
                        Some("Ctrl+Alt+i"),
                    ),
                    snap(
                        "Bottom Left",
                        P::BottomLeft,
                        Area(0, 6, 6, 6),
                        Some("Ctrl+Alt+j"),
                    ),
                    snap(
                        "Bottom Right",
                        P::BottomRight,
                        Area(6, 6, 6, 6),
                        Some("Ctrl+Alt+k"),
                    ),
                ],
            },
            Group {
                items: vec![
                    Item {
                        label: "Next Display",
                        action: Action::MoveToOutput(Direction::Right),
                        icon: Icon::Named("go-next-symbolic"),
                        default_binding: Some("Super+Ctrl+Alt+Right"),
                    },
                    Item {
                        label: "Previous Display",
                        action: Action::MoveToOutput(Direction::Left),
                        icon: Icon::Named("go-previous-symbolic"),
                        default_binding: Some("Super+Ctrl+Alt+Left"),
                    },
                ],
            },
        ],
        vec![
            Group {
                items: vec![
                    snap(
                        "First Third",
                        P::LeftThird,
                        Area(0, 0, 4, 12),
                        Some("Ctrl+Alt+d"),
                    ),
                    snap(
                        "Center Third",
                        P::CenterThird,
                        Area(4, 0, 4, 12),
                        Some("Ctrl+Alt+f"),
                    ),
                    snap(
                        "Last Third",
                        P::RightThird,
                        Area(8, 0, 4, 12),
                        Some("Ctrl+Alt+g"),
                    ),
                    snap(
                        "First Two Thirds",
                        P::LeftTwoThirds,
                        Area(0, 0, 8, 12),
                        Some("Ctrl+Alt+e"),
                    ),
                    snap(
                        "Center Two Thirds",
                        P::CenterTwoThirds,
                        Area(2, 0, 8, 12),
                        Some("Ctrl+Alt+r"),
                    ),
                    snap(
                        "Last Two Thirds",
                        P::RightTwoThirds,
                        Area(4, 0, 8, 12),
                        Some("Ctrl+Alt+t"),
                    ),
                ],
            },
            Group {
                items: vec![
                    Item {
                        label: "Maximize",
                        action: Action::Maximize,
                        icon: Area(0, 0, 12, 12),
                        default_binding: Some("Ctrl+Alt+Return"),
                    },
                    snap(
                        "Almost Maximize",
                        P::AlmostMaximize,
                        Area(1, 1, 10, 10),
                        None,
                    ),
                    adjust(
                        "Maximize Height",
                        A::MaximizeHeight,
                        Area(4, 0, 4, 12),
                        Some("Ctrl+Alt+Shift+Up"),
                    ),
                    adjust(
                        "Make Smaller",
                        A::Smaller,
                        Icon::Named("zoom-out-symbolic"),
                        Some("Ctrl+Alt+minus"),
                    ),
                    adjust(
                        "Make Larger",
                        A::Larger,
                        Icon::Named("zoom-in-symbolic"),
                        Some("Ctrl+Alt+equal"),
                    ),
                    snap("Center", P::Center, Area(3, 3, 6, 6), Some("Ctrl+Alt+c")),
                    adjust(
                        "Restore",
                        A::Restore,
                        Icon::Named("edit-undo-symbolic"),
                        Some("Ctrl+Alt+BackSpace"),
                    ),
                ],
            },
        ],
    ]
}

#[cfg(test)]
pub fn all() -> impl Iterator<Item = Item> {
    columns()
        .into_iter()
        .flatten()
        .flat_map(|group| group.items)
}
