// SPDX-License-Identifier: GPL-3.0-only

//! Snapfit's panel applet: an icon in the COSMIC panel that shows Snapfit is
//! active, with a popup for quick settings and the main shortcuts.

// Shared with the Snapfit window; the applet uses only part of them.
#[allow(dead_code)]
#[path = "../items.rs"]
mod items;
#[allow(dead_code)]
#[path = "../shortcuts.rs"]
mod shortcuts;

use cosmic::app::Core;
use cosmic::applet::{menu_button, padded_control};
use cosmic::cosmic_config::{self, ConfigGet, ConfigSet, CosmicConfigEntry};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup;
use cosmic::iced::window::Id;
use cosmic::iced::{Alignment, Length, Subscription};
use cosmic::prelude::*;
use cosmic::widget::{self, divider, text, toggler};
use cosmic_comp_config::CosmicCompConfig;
use cosmic_comp_config::snapping::SnappingConfig;
use cosmic_settings_config::shortcuts::action::{SnapPosition, WindowAdjustment};
use cosmic_settings_config::shortcuts::{Action, Shortcuts};

const COMP_CONFIG_ID: &str = "com.system76.CosmicComp";
const ICON: &str = "io.github.eduardafa.Snapfit";

/// The shortcuts listed in the popup, as a reminder.
const REMINDERS: [(&str, Action); 6] = [
    (
        "Left / Right Half",
        Action::SnapWindow(SnapPosition::LeftHalf),
    ),
    ("First Third", Action::SnapWindow(SnapPosition::LeftThird)),
    ("Maximize", Action::Maximize),
    ("Center", Action::SnapWindow(SnapPosition::Center)),
    ("Restore", Action::AdjustWindow(WindowAdjustment::Restore)),
    (
        "Make Larger",
        Action::AdjustWindow(WindowAdjustment::Larger),
    ),
];

fn main() -> cosmic::iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()),
        )
        .init();
    cosmic::applet::run::<Applet>(())
}

struct Applet {
    core: Core,
    popup: Option<Id>,
    comp_config: Option<cosmic_config::Config>,
    snapping: SnappingConfig,
    /// Whether the running compositor is the Snapfit build
    compositor_ok: bool,
    /// Reminder lines: name and current shortcut
    reminders: Vec<(&'static str, String)>,
}

#[derive(Debug, Clone)]
enum Message {
    TogglePopup,
    PopupClosed(Id),
    Snapping(SnappingConfig),
    DragToSnap(bool),
    OpenSettings,
}

impl cosmic::Application for Applet {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.eduardafa.SnapfitApplet";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<cosmic::Action<Message>>) {
        let comp_config =
            cosmic_config::Config::new(COMP_CONFIG_ID, CosmicCompConfig::VERSION).ok();
        let snapping = comp_config
            .as_ref()
            .and_then(|config| config.get("snapping").ok())
            .unwrap_or_default();
        let applet = Applet {
            core,
            popup: None,
            comp_config,
            snapping,
            compositor_ok: compositor_is_snapfit(),
            reminders: Vec::new(),
        };
        (applet, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Message> {
        // Stay in sync when the Snapfit window changes the same settings.
        self.core()
            .watch_config::<CosmicCompConfig>(COMP_CONFIG_ID)
            .map(|update| Message::Snapping(update.config.snapping))
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        match message {
            Message::TogglePopup => {
                if let Some(popup) = self.popup.take() {
                    return destroy_popup(popup);
                }
                // Refresh what the popup shows each time it opens.
                self.compositor_ok = compositor_is_snapfit();
                self.reminders = read_reminders();
                return cosmic::surface::surface_task(cosmic::surface::action::app_popup(
                    |_| Default::default(),
                    |app: &mut Self| {
                        let id = Id::unique();
                        app.popup = Some(id);
                        app.core.applet.get_popup_settings(
                            app.core.main_window_id().unwrap(),
                            id,
                            None,
                            None,
                            None,
                        )
                    },
                    None,
                ));
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }
            Message::Snapping(snapping) => self.snapping = snapping,
            Message::DragToSnap(enabled) => {
                self.snapping.drag_to_snap = enabled;
                if let Some(config) = &self.comp_config
                    && let Err(why) = config.set("snapping", self.snapping)
                {
                    tracing::error!(?why, "failed to save the snapping settings");
                }
            }
            Message::OpenSettings => {
                open_settings();
                if let Some(popup) = self.popup.take() {
                    return destroy_popup(popup);
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        // The full-color Mosaic icon, at the size of the panel's symbolic icons.
        let (width, height) = self.core.applet.suggested_size(true);
        let icon = widget::icon(widget::icon::from_name(ICON).size(width).into())
            .width(Length::Fixed(f32::from(width)))
            .height(Length::Fixed(f32::from(height)));
        self.core
            .applet
            .autosize_window(
                self.core
                    .applet
                    .button_from_element(icon, true)
                    .on_press(Message::TogglePopup),
            )
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        let separator = || {
            padded_control(divider::horizontal::default())
                .padding([spacing.space_xxs, spacing.space_s])
        };

        let status = if self.compositor_ok {
            "Active: shortcuts and snap areas are on"
        } else {
            "Not active: the Snapfit compositor isn't installed"
        };
        let mut content = widget::column::with_capacity(12)
            .padding([8, 0])
            .push(padded_control(
                widget::column::with_capacity(2)
                    .push(text::heading("Snapfit"))
                    .push(text::caption(status)),
            ))
            .push(separator())
            .push(padded_control(
                toggler(self.snapping.drag_to_snap)
                    .on_toggle(Message::DragToSnap)
                    .label("Snap windows by dragging".to_string())
                    .text_size(14)
                    .width(Length::Fill),
            ))
            .push(separator());

        for (name, keys) in &self.reminders {
            content = content.push(padded_control(
                widget::row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .push(text::body(*name).width(Length::Fill))
                    .push(text::body(keys.as_str())),
            ));
        }
        content = content
            .push(separator())
            .push(menu_button(text::body("Snapfit Settings…")).on_press(Message::OpenSettings));

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

/// The installed compositor package is Snapfit's build.
fn compositor_is_snapfit() -> bool {
    std::process::Command::new("dpkg-query")
        .args(["-W", "-f=${Version}", "cosmic-comp"])
        .output()
        .map(|out| {
            let version = String::from_utf8_lossy(&out.stdout);
            version.contains("snapfit") || version.contains("cosmicsnap")
        })
        .unwrap_or(false)
}

/// The current shortcut of each reminder action, or "Not set".
fn read_reminders() -> Vec<(&'static str, String)> {
    let Ok(config) = cosmic_settings_config::shortcuts::context() else {
        return Vec::new();
    };
    let custom: Shortcuts = config.get("custom").unwrap_or_default();
    let defaults: Shortcuts = config.get("defaults").unwrap_or_default();
    REMINDERS
        .iter()
        .map(|(name, action)| {
            let keys = shortcuts::bindings_for(&custom, &defaults, action)
                .first()
                .map_or_else(|| "Not set".to_string(), shortcuts::display);
            (*name, keys)
        })
        .collect()
}

/// Open the Snapfit window, installed next to this applet.
fn open_settings() {
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("snapfit")))
        .filter(|path| path.exists())
        .unwrap_or_else(|| "snapfit".into());
    std::thread::spawn(move || match std::process::Command::new(&program).spawn() {
        Ok(mut child) => {
            let _ = child.wait();
        }
        Err(why) => tracing::error!(?why, ?program, "cannot open Snapfit"),
    });
}
