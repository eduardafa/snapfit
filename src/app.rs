// SPDX-License-Identifier: GPL-3.0-only

use std::io;

use cosmic::cosmic_config::{self, ConfigGet, ConfigSet};
use cosmic::iced::keyboard::{Key, Location, Modifiers, key::Named};
use cosmic::iced::platform_specific::shell::wayland::commands::keyboard_shortcuts_inhibit;
use cosmic::iced::platform_specific::shell::wayland::keymap;
use cosmic::iced::{Alignment, Length, Subscription, event};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};
use cosmic_settings_config::shortcuts::{
    self, Binding, Modifiers as BindingModifiers, Shortcuts, action::SnapPosition,
};

use crate::positions;
use crate::shortcuts::{self as snap, Displaced};

pub struct App {
    core: cosmic::Core,
    config: Option<cosmic_config::Config>,
    /// The user's custom shortcuts, which hold the snap shortcuts.
    custom: Shortcuts,
    /// The system's default shortcuts, used to warn about conflicts.
    defaults: Shortcuts,
    /// The position whose shortcut is being recorded.
    recording: Option<SnapPosition>,
    /// A message about the last change, shown above the list.
    notice: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Record(SnapPosition),
    Clear(SnapPosition),
    CancelRecording,
    KeyPressed(Key, Location, Modifiers),
    ResetToDefaults,
    DismissNotice,
}

impl cosmic::Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.eduardafa.CosmicSnap";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: ()) -> (Self, Task<cosmic::Action<Message>>) {
        let config = shortcuts::context()
            .inspect_err(|why| tracing::error!(?why, "cannot open the shortcuts config"))
            .ok();
        let (custom, defaults) = match &config {
            Some(config) => (read_custom(config), config.get("defaults").unwrap_or_default()),
            None => Default::default(),
        };

        let mut app = App {
            core,
            config,
            custom,
            defaults,
            recording: None,
            notice: None,
        };
        app.set_header_title("Cosmic Snap".into());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("Cosmic Snap".into(), id),
            None => Task::none(),
        };
        (app, title)
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        match message {
            Message::Record(position) => {
                self.recording = Some(position);
                self.notice = None;
                // Let this window see shortcuts the desktop would otherwise act on.
                return keyboard_shortcuts_inhibit::inhibit_shortcuts(true).discard();
            }
            Message::CancelRecording => return self.stop_recording(),
            Message::KeyPressed(key, location, modifiers) => {
                let Some(position) = self.recording else {
                    return Task::none();
                };
                if key == Key::Named(Named::Escape) && modifiers.is_empty() {
                    return self.stop_recording();
                }
                let Some(sym) = keymap::key_to_keysym(key, location) else {
                    return Task::none();
                };
                let sym = xkbcommon::xkb::Keysym::new(sym.raw());
                let binding = Binding::new(binding_modifiers(modifiers), Some(sym));
                if !binding.has_modifier() && shortcuts::is_forbidden_unmodified_keysym(sym) {
                    self.notice = Some(
                        "Add a modifier like Ctrl, Alt or Super to that key.".to_string(),
                    );
                    return Task::none();
                }

                let shown = snap::display(&binding);
                let displaced = snap::assign(&mut self.custom, &self.defaults, position, binding);
                self.notice = displaced.map(|displaced| match displaced {
                    Displaced::Snap(other) => format!(
                        "{shown} moved here from {}, which has no shortcut now.",
                        positions::label(other)
                    ),
                    Displaced::Other(action) => format!(
                        "{shown} was used for {action:?}. Snapping now takes priority."
                    ),
                });
                self.save();
                return self.stop_recording();
            }
            Message::Clear(position) => {
                snap::clear(&mut self.custom, position);
                self.save();
            }
            Message::ResetToDefaults => {
                snap::reset_to_defaults(&mut self.custom);
                self.notice = Some("Restored the Rectangle-style shortcuts.".to_string());
                self.save();
            }
            Message::DismissNotice => self.notice = None,
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        let mut content = widget::column::with_capacity(positions::GROUPS.len() + 2)
            .spacing(spacing.space_m)
            .push(
                widget::text::body(
                    "Click a shortcut, then press the keys you want. \
                     Alt is the Option key on Apple keyboards. \
                     Works on floating windows.",
                ),
            );

        if let Some(notice) = &self.notice {
            content = content.push(
                widget::row::with_capacity(2)
                    .spacing(spacing.space_s)
                    .align_y(Alignment::Center)
                    .push(widget::text::body(notice.as_str()).width(Length::Fill))
                    .push(widget::button::text("Dismiss").on_press(Message::DismissNotice)),
            );
        }

        for group in positions::GROUPS {
            let mut section = settings::section().title(group.title);
            for &position in group.positions {
                section = section.add(
                    settings::item::builder(positions::label(position))
                        .icon(preview(position))
                        .control(self.shortcut_control(position)),
                );
            }
            content = content.push(section);
        }

        content = content.push(
            widget::row::with_capacity(1).push(
                widget::button::standard("Restore Rectangle defaults")
                    .on_press(Message::ResetToDefaults),
            ),
        );

        widget::scrollable(
            widget::container(content.max_width(640))
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(spacing.space_m),
        )
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.recording.is_none() {
            return Subscription::none();
        }
        event::listen_with(|event, _, _| match event {
            cosmic::iced::Event::Keyboard(cosmic::iced::keyboard::Event::KeyPressed {
                key,
                location,
                modifiers,
                ..
            }) => match key {
                // Wait for the non-modifier key.
                Key::Named(Named::Super | Named::Alt | Named::Control | Named::Shift) => None,
                key => Some(Message::KeyPressed(key, location, modifiers)),
            },
            _ => None,
        })
    }
}

impl App {
    fn shortcut_control(&self, position: SnapPosition) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        if self.recording == Some(position) {
            return widget::row::with_capacity(2)
                .spacing(spacing.space_xs)
                .align_y(Alignment::Center)
                .push(widget::button::suggested("Press keys…"))
                .push(widget::button::text("Cancel").on_press(Message::CancelRecording))
                .into();
        }

        let bindings = snap::bindings_for(&self.custom, position);
        let label = if bindings.is_empty() {
            "Record shortcut".to_string()
        } else {
            bindings.iter().map(snap::display).collect::<Vec<_>>().join(", ")
        };
        let mut row = widget::row::with_capacity(2)
            .spacing(spacing.space_xs)
            .align_y(Alignment::Center)
            .push(widget::button::standard(label).on_press(Message::Record(position)));
        if !bindings.is_empty() {
            row = row.push(
                widget::button::icon(widget::icon::from_name("edit-clear-symbolic"))
                    .tooltip("Remove shortcut")
                    .on_press(Message::Clear(position)),
            );
        }
        row.into()
    }

    fn stop_recording(&mut self) -> Task<cosmic::Action<Message>> {
        self.recording = None;
        keyboard_shortcuts_inhibit::inhibit_shortcuts(false).discard()
    }

    fn save(&self) {
        let Some(config) = &self.config else {
            return;
        };
        if let Err(why) = config.set("custom", self.custom.clone()) {
            tracing::error!(?why, "failed to write the shortcuts config");
        }
    }
}

fn read_custom(config: &cosmic_config::Config) -> Shortcuts {
    match config.get::<Shortcuts>("custom") {
        Ok(shortcuts) => shortcuts,
        Err(cosmic_config::Error::GetKey(_, why)) if why.kind() == io::ErrorKind::NotFound => {
            Shortcuts::default()
        }
        Err(why) => {
            tracing::error!(?why, "cannot read the custom shortcuts");
            Shortcuts::default()
        }
    }
}

fn binding_modifiers(modifiers: Modifiers) -> BindingModifiers {
    let mut result = BindingModifiers::new();
    if modifiers.logo() {
        result = result.logo();
    }
    if modifiers.control() {
        result = result.ctrl();
    }
    if modifiers.alt() {
        result = result.alt();
    }
    if modifiers.shift() {
        result = result.shift();
    }
    result
}

/// A small screen with the snap area highlighted, like Rectangle's icons.
fn preview<'a>(position: SnapPosition) -> Element<'a, Message> {
    const UNIT_W: u16 = 6;
    const UNIT_H: u16 = 4;
    let (x, y, w, h) = positions::preview_area(position);

    let highlight = widget::container(widget::Space::new())
        .width(f32::from(w * UNIT_W))
        .height(f32::from(h * UNIT_H))
        .class(cosmic::theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            widget::container::Style {
                background: Some(cosmic::iced::Color::from(cosmic.accent_color()).into()),
                border: cosmic::iced::Border {
                    radius: 1.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }));

    let placed = widget::column::with_capacity(2)
        .push(widget::Space::new().height(f32::from(y * UNIT_H)))
        .push(
            widget::row::with_capacity(2)
                .push(widget::Space::new().width(f32::from(x * UNIT_W)))
                .push(highlight),
        );

    widget::container(placed)
        .width(f32::from(6 * UNIT_W + 4))
        .height(f32::from(6 * UNIT_H + 4))
        .padding(2)
        .class(cosmic::theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            widget::container::Style {
                border: cosmic::iced::Border {
                    color: cosmic::iced::Color::from(cosmic.on_bg_color()),
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..Default::default()
            }
        }))
        .into()
}
