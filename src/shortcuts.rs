// SPDX-License-Identifier: GPL-3.0-only

//! Reading and changing window shortcuts in COSMIC's shortcuts config.
//!
//! Changes go into the user's `custom` shortcuts, next to any other custom
//! shortcuts, which are kept as they are. Some actions (like Maximize) also have
//! system default shortcuts; those are shown too, and turned off with a
//! `Disable` entry when the user replaces or removes them. The compositor
//! watches the file and applies changes immediately.

use std::str::FromStr;

use cosmic_settings_config::shortcuts::{Action, Binding, Shortcuts};

use crate::items::Item;

/// The bindings that currently run `action`: the user's own first, then the
/// system defaults the user has not overridden.
pub fn bindings_for(custom: &Shortcuts, defaults: &Shortcuts, action: &Action) -> Vec<Binding> {
    let mut own: Vec<Binding> = custom
        .iter()
        .filter(|(_, a)| *a == action)
        .map(|(binding, _)| binding.clone())
        .collect();
    own.sort_by_key(ToString::to_string);
    let mut system: Vec<Binding> = defaults
        .iter()
        .filter(|(binding, a)| *a == action && !custom.0.contains_key(*binding))
        .map(|(binding, _)| binding.clone())
        .collect();
    system.sort_by_key(ToString::to_string);
    own.extend(system);
    own
}

/// Make `binding` the only shortcut for `action`. Returns the action that
/// `binding` ran before, if it ran something else.
pub fn assign(
    custom: &mut Shortcuts,
    defaults: &Shortcuts,
    action: &Action,
    binding: Binding,
) -> Option<Action> {
    let displaced = custom
        .0
        .get(&binding)
        .or_else(|| defaults.0.get(&binding))
        .filter(|existing| *existing != action && **existing != Action::Disable)
        .cloned();

    clear(custom, defaults, action);
    custom.0.insert(binding, action.clone());
    displaced
}

/// Remove every shortcut for `action`, including system defaults.
pub fn clear(custom: &mut Shortcuts, defaults: &Shortcuts, action: &Action) {
    custom.0.retain(|_, a| a != action);
    for (binding, a) in defaults.iter() {
        if a == action {
            custom.0.insert(binding.clone(), Action::Disable);
        }
    }
}

/// Put every listed action back to its Rectangle-style default, and bring
/// back any system default shortcut for it that was turned off.
pub fn reset_to_defaults(custom: &mut Shortcuts, defaults: &Shortcuts, items: &[Item]) {
    for item in items {
        custom.0.retain(|binding, a| {
            *a != item.action
                && !(*a == Action::Disable && defaults.0.get(binding) == Some(&item.action))
        });
    }
    for item in items {
        if let Some(key) = item.default_binding {
            let binding = Binding::from_str(key).expect("default bindings are valid");
            custom.0.insert(binding, item.action.clone());
        }
    }
}

/// A binding as shown in a list, e.g. `Ctrl + Alt + D` or `Ctrl + Alt + ←`.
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
        parts.push(key_name(key));
    }
    parts.join(" + ")
}

/// A binding as compact as possible, for the shortcut fields: `Ctrl Alt D`.
pub fn compact(binding: &Binding) -> String {
    display(binding).replace(" + ", " ")
}

fn key_name(key: xkbcommon::xkb::Keysym) -> String {
    let name = xkbcommon::xkb::keysym_get_name(key);
    match name.as_str() {
        "Left" => "←".to_string(),
        "Right" => "→".to_string(),
        "Up" => "↑".to_string(),
        "Down" => "↓".to_string(),
        "Return" => "Enter".to_string(),
        "BackSpace" => "Backspace".to_string(),
        "minus" => "-".to_string(),
        "equal" => "=".to_string(),
        single if single.chars().count() == 1 => single.to_uppercase(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_settings_config::shortcuts::action::SnapPosition;

    fn binding(s: &str) -> Binding {
        Binding::from_str(s).unwrap()
    }

    const LEFT_THIRD: Action = Action::SnapWindow(SnapPosition::LeftThird);
    const CENTER: Action = Action::SnapWindow(SnapPosition::Center);

    #[test]
    fn assign_replaces_previous_binding() {
        let mut custom = Shortcuts::default();
        let defaults = Shortcuts::default();
        assign(&mut custom, &defaults, &LEFT_THIRD, binding("Ctrl+Alt+d"));
        assign(&mut custom, &defaults, &LEFT_THIRD, binding("Ctrl+Alt+1"));
        assert_eq!(
            bindings_for(&custom, &defaults, &LEFT_THIRD),
            vec![binding("Ctrl+Alt+1")]
        );
    }

    #[test]
    fn assign_reports_what_it_takes_over() {
        let mut custom = Shortcuts::default();
        let mut defaults = Shortcuts::default();
        defaults.0.insert(binding("Alt+F4"), Action::Close);
        assign(&mut custom, &defaults, &LEFT_THIRD, binding("Ctrl+Alt+d"));
        assert_eq!(
            assign(&mut custom, &defaults, &CENTER, binding("Ctrl+Alt+d")),
            Some(LEFT_THIRD)
        );
        assert!(bindings_for(&custom, &defaults, &LEFT_THIRD).is_empty());
        assert_eq!(
            assign(&mut custom, &defaults, &CENTER, binding("Alt+F4")),
            Some(Action::Close)
        );
    }

    #[test]
    fn system_defaults_show_and_can_be_removed() {
        let mut custom = Shortcuts::default();
        let mut defaults = Shortcuts::default();
        defaults.0.insert(binding("Super+m"), Action::Maximize);
        assert_eq!(
            bindings_for(&custom, &defaults, &Action::Maximize),
            vec![binding("Super+m")]
        );
        clear(&mut custom, &defaults, &Action::Maximize);
        assert!(bindings_for(&custom, &defaults, &Action::Maximize).is_empty());
        assert_eq!(custom.0.get(&binding("Super+m")), Some(&Action::Disable));
    }

    #[test]
    fn reset_restores_system_defaults_and_keeps_other_shortcuts() {
        let mut custom = Shortcuts::default();
        let mut defaults = Shortcuts::default();
        defaults.0.insert(binding("Super+m"), Action::Maximize);
        custom
            .0
            .insert(binding("Super+Return"), Action::Spawn("cosmic-term".into()));
        clear(&mut custom, &defaults, &Action::Maximize);

        let items: Vec<Item> = crate::items::all().collect();
        reset_to_defaults(&mut custom, &defaults, &items);

        assert_eq!(
            custom.0.get(&binding("Super+Return")),
            Some(&Action::Spawn("cosmic-term".into()))
        );
        let maximize = bindings_for(&custom, &defaults, &Action::Maximize);
        assert!(maximize.contains(&binding("Super+m")));
        assert!(maximize.contains(&binding("Ctrl+Alt+Return")));
        assert_eq!(
            bindings_for(&custom, &defaults, &LEFT_THIRD),
            vec![binding("Ctrl+Alt+d")]
        );
    }

    #[test]
    fn defaults_parse_and_do_not_collide() {
        let mut seen = std::collections::HashSet::new();
        for item in crate::items::all() {
            if let Some(key) = item.default_binding {
                let binding = Binding::from_str(key).unwrap();
                assert!(binding.key.is_some(), "{key}");
                assert!(seen.insert(binding), "{key} is used twice");
            }
        }
    }

    #[test]
    fn display_is_readable() {
        assert_eq!(display(&binding("Ctrl+Alt+d")), "Ctrl + Alt + D");
        assert_eq!(compact(&binding("Ctrl+Alt+Left")), "Ctrl Alt ←");
        assert_eq!(compact(&binding("Ctrl+Alt+minus")), "Ctrl Alt -");
    }
}
