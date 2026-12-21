// SPDX-License-Identifier: GPL-3.0-only

//! Reading and changing snap shortcuts in COSMIC's shortcuts config.
//!
//! Snap shortcuts live in the user's `custom` shortcuts, next to any other
//! custom shortcuts, which are always kept as they are. The compositor watches
//! that file and applies changes immediately.

use std::str::FromStr;

use cosmic_settings_config::shortcuts::{Action, Binding, Shortcuts, action::SnapPosition};

use crate::positions;

/// The bindings currently assigned to `position`, sorted for stable display.
pub fn bindings_for(custom: &Shortcuts, position: SnapPosition) -> Vec<Binding> {
    let mut bindings: Vec<Binding> = custom
        .iter()
        .filter(|(_, action)| **action == Action::SnapWindow(position))
        .map(|(binding, _)| binding.clone())
        .collect();
    bindings.sort_by_key(ToString::to_string);
    bindings
}

/// What assigning a binding took away from something else.
#[derive(Debug, PartialEq, Eq)]
pub enum Displaced {
    /// Another snap position used it; it no longer has that shortcut.
    Snap(SnapPosition),
    /// A system or other custom shortcut used it; the snap now takes priority.
    Other(Action),
}

/// Make `binding` the only shortcut for `position`.
pub fn assign(
    custom: &mut Shortcuts,
    defaults: &Shortcuts,
    position: SnapPosition,
    binding: Binding,
) -> Option<Displaced> {
    let action = Action::SnapWindow(position);
    let displaced = custom
        .0
        .get(&binding)
        .or_else(|| defaults.0.get(&binding))
        .filter(|existing| **existing != action && **existing != Action::Disable)
        .map(|existing| match existing {
            Action::SnapWindow(other) => Displaced::Snap(*other),
            other => Displaced::Other(other.clone()),
        });

    clear(custom, position);
    custom.0.insert(binding, action);
    displaced
}

/// Remove every shortcut for `position`.
pub fn clear(custom: &mut Shortcuts, position: SnapPosition) {
    custom
        .0
        .retain(|_, action| *action != Action::SnapWindow(position));
}

/// Replace all snap shortcuts with the Rectangle-style defaults.
pub fn reset_to_defaults(custom: &mut Shortcuts) {
    custom
        .0
        .retain(|_, action| !matches!(action, Action::SnapWindow(_)));
    for position in positions::all() {
        let binding = Binding::from_str(positions::default_binding(position))
            .expect("default bindings are valid");
        custom.0.insert(binding, Action::SnapWindow(position));
    }
}

/// A binding as shown in the app, e.g. `Ctrl + Alt + D` or `Ctrl + Alt + ←`.
pub fn display(binding: &Binding) -> String {
    let mut parts = Vec::new();
    if binding.modifiers.logo {
        parts.push("Super".to_string());
    }
    if binding.modifiers.ctrl {
        parts.push("Ctrl".to_string());
    }
    if binding.modifiers.alt {
        parts.push("Alt".to_string());
    }
    if binding.modifiers.shift {
        parts.push("Shift".to_string());
    }
    if let Some(key) = binding.key {
        let name = xkbcommon::xkb::keysym_get_name(key);
        parts.push(match name.as_str() {
            "Left" => "←".to_string(),
            "Right" => "→".to_string(),
            "Up" => "↑".to_string(),
            "Down" => "↓".to_string(),
            "Return" => "Enter".to_string(),
            single if single.chars().count() == 1 => single.to_uppercase(),
            other => other.to_string(),
        });
    }
    parts.join(" + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(s: &str) -> Binding {
        Binding::from_str(s).unwrap()
    }

    #[test]
    fn assign_replaces_previous_binding_for_position() {
        let mut custom = Shortcuts::default();
        let defaults = Shortcuts::default();
        assign(&mut custom, &defaults, SnapPosition::LeftThird, binding("Ctrl+Alt+d"));
        assign(&mut custom, &defaults, SnapPosition::LeftThird, binding("Ctrl+Alt+1"));
        assert_eq!(
            bindings_for(&custom, SnapPosition::LeftThird),
            vec![binding("Ctrl+Alt+1")]
        );
    }

    #[test]
    fn assign_takes_binding_from_other_snap_position() {
        let mut custom = Shortcuts::default();
        let defaults = Shortcuts::default();
        assign(&mut custom, &defaults, SnapPosition::LeftThird, binding("Ctrl+Alt+d"));
        let displaced =
            assign(&mut custom, &defaults, SnapPosition::Center, binding("Ctrl+Alt+d"));
        assert_eq!(displaced, Some(Displaced::Snap(SnapPosition::LeftThird)));
        assert!(bindings_for(&custom, SnapPosition::LeftThird).is_empty());
    }

    #[test]
    fn assign_reports_system_shortcut_it_overrides() {
        let mut custom = Shortcuts::default();
        let mut defaults = Shortcuts::default();
        defaults.0.insert(binding("Alt+F4"), Action::Close);
        let displaced = assign(&mut custom, &defaults, SnapPosition::Center, binding("Alt+F4"));
        assert_eq!(displaced, Some(Displaced::Other(Action::Close)));
    }

    #[test]
    fn other_custom_shortcuts_are_kept() {
        let mut custom = Shortcuts::default();
        custom
            .0
            .insert(binding("Super+Return"), Action::Spawn("cosmic-term".into()));
        reset_to_defaults(&mut custom);
        clear(&mut custom, SnapPosition::Center);
        assert_eq!(
            custom.0.get(&binding("Super+Return")),
            Some(&Action::Spawn("cosmic-term".into()))
        );
        assert_eq!(bindings_for(&custom, SnapPosition::LeftHalf).len(), 1);
        assert!(bindings_for(&custom, SnapPosition::Center).is_empty());
    }

    #[test]
    fn display_is_readable() {
        assert_eq!(display(&binding("Ctrl+Alt+d")), "Ctrl + Alt + D");
        assert_eq!(display(&binding("Ctrl+Alt+Left")), "Ctrl + Alt + ←");
    }
}
