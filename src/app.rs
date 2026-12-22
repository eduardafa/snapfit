// SPDX-License-Identifier: GPL-3.0-only

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use cosmic::cosmic_config::{self, ConfigGet, ConfigSet, CosmicConfigEntry};
use cosmic::cosmic_theme::{Theme, ThemeBuilder};
use cosmic::iced::keyboard::{Key, Location, Modifiers, key::Named};
use cosmic::iced::platform_specific::shell::wayland::commands::keyboard_shortcuts_inhibit;
use cosmic::iced::platform_specific::shell::wayland::keymap;
use cosmic::iced::{Alignment, Length, Subscription, event};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};
use cosmic_comp_config::snapping::{SnapTarget, SnapZones, SnappingConfig};
use cosmic_settings_config::shortcuts::{self, Binding, Modifiers as BindingModifiers, Shortcuts};

use crate::items::{self, Icon, Item};
use crate::shortcuts as keys;

/// The compositor's own settings, where its snapping options live.
const COMP_CONFIG_ID: &str = "com.system76.CosmicComp";
const COMP_CONFIG_VERSION: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Shortcuts,
    SnapAreas,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    TopLeft,
    Top,
    TopRight,
    Left,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Zone {
    fn label(self) -> &'static str {
        match self {
            Zone::TopLeft => "Top left corner",
            Zone::Top => "Top edge",
            Zone::TopRight => "Top right corner",
            Zone::Left => "Left edge",
            Zone::Right => "Right edge",
            Zone::BottomLeft => "Bottom left corner",
            Zone::Bottom => "Bottom edge",
            Zone::BottomRight => "Bottom right corner",
        }
    }

    fn get(self, zones: &SnapZones) -> SnapTarget {
        match self {
            Zone::TopLeft => zones.top_left,
            Zone::Top => zones.top,
            Zone::TopRight => zones.top_right,
            Zone::Left => zones.left,
            Zone::Right => zones.right,
            Zone::BottomLeft => zones.bottom_left,
            Zone::Bottom => zones.bottom,
            Zone::BottomRight => zones.bottom_right,
        }
    }

    fn set(self, zones: &mut SnapZones, target: SnapTarget) {
        *match self {
            Zone::TopLeft => &mut zones.top_left,
            Zone::Top => &mut zones.top,
            Zone::TopRight => &mut zones.top_right,
            Zone::Left => &mut zones.left,
            Zone::Right => &mut zones.right,
            Zone::BottomLeft => &mut zones.bottom_left,
            Zone::Bottom => &mut zones.bottom,
            Zone::BottomRight => &mut zones.bottom_right,
        } = target;
    }
}

/// What a snap area can do, in the order the dropdowns list them.
const TARGETS: [(SnapTarget, &str); 18] = [
    (SnapTarget::Off, "Nothing"),
    (SnapTarget::Maximize, "Maximize"),
    (SnapTarget::AlmostMaximize, "Almost Maximize"),
    (SnapTarget::LeftHalf, "Left Half"),
    (SnapTarget::RightHalf, "Right Half"),
    (SnapTarget::CenterHalf, "Center Half"),
    (SnapTarget::TopHalf, "Top Half"),
    (SnapTarget::BottomHalf, "Bottom Half"),
    (SnapTarget::TopLeft, "Top Left"),
    (SnapTarget::TopRight, "Top Right"),
    (SnapTarget::BottomLeft, "Bottom Left"),
    (SnapTarget::BottomRight, "Bottom Right"),
    (SnapTarget::LeftThird, "First Third"),
    (SnapTarget::CenterThird, "Center Third"),
    (SnapTarget::RightThird, "Last Third"),
    (SnapTarget::LeftTwoThirds, "First Two Thirds"),
    (SnapTarget::CenterTwoThirds, "Center Two Thirds"),
    (SnapTarget::RightTwoThirds, "Last Two Thirds"),
];

const TARGET_LABELS: [&str; 18] = {
    let mut labels = [""; 18];
    let mut i = 0;
    while i < TARGETS.len() {
        labels[i] = TARGETS[i].1;
        i += 1;
    }
    labels
};

pub struct App {
    core: cosmic::Core,
    tab: Tab,
    shortcuts_config: Option<cosmic_config::Config>,
    comp_config: Option<cosmic_config::Config>,
    /// Every action in the Shortcuts tab, in display order.
    items: Vec<Item>,
    /// The Shortcuts tab's two columns, as groups of indices into `items`.
    columns: Vec<Vec<Vec<usize>>>,
    /// The user's custom shortcuts, which hold the window shortcuts.
    custom: Shortcuts,
    /// The system's default shortcuts.
    defaults: Shortcuts,
    snapping: SnappingConfig,
    /// The gap between tiled or snapped windows, from the COSMIC theme
    gap: u32,
    /// The theme never allows a gap smaller than the active window hint
    min_gap: u32,
    /// The item whose shortcut is being recorded.
    recording: Option<usize>,
    /// A message about the last change.
    notice: Option<String>,
    /// Screenshot mode: save a picture of each tab here, then quit.
    screenshot_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub enum Message {
    SelectTab(Tab),
    Record(usize),
    Clear(usize),
    CancelRecording,
    KeyPressed(Key, Location, Modifiers),
    DismissNotice,
    DragToSnap(bool),
    ZoneTarget(Zone, usize),
    CycleSizes(bool),
    AlmostMaximize(u8),
    DoubleClickMaximize(bool),
    Gap(u32),
    RestoreDefaults,
    /// Screenshot mode: show tab `n` and photograph it (3 = done)
    ScreenshotTab(usize),
    SaveScreenshot(usize, cosmic::iced::window::Screenshot),
}

impl cosmic::Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.eduardafa.Snapfit";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: ()) -> (Self, Task<cosmic::Action<Message>>) {
        let shortcuts_config = shortcuts::context()
            .inspect_err(|why| tracing::error!(?why, "cannot open the shortcuts config"))
            .ok();
        let (custom, defaults) = match &shortcuts_config {
            Some(config) => (
                read_or_default(config, "custom"),
                config.get("defaults").unwrap_or_default(),
            ),
            None => Default::default(),
        };
        let comp_config = cosmic_config::Config::new(COMP_CONFIG_ID, COMP_CONFIG_VERSION)
            .inspect_err(|why| tracing::error!(?why, "cannot open the compositor config"))
            .ok();
        let snapping = comp_config
            .as_ref()
            .map(|config| read_or_default(config, "snapping"))
            .unwrap_or_default();

        let (gap, min_gap) = ThemeBuilder::dark_config()
            .ok()
            .map(|config| ThemeBuilder::get_entry(&config).unwrap_or_else(|(_, b)| b))
            .map_or((8, 0), |builder| (builder.gaps.1, builder.active_hint));

        let mut items = Vec::new();
        let columns = items::columns()
            .into_iter()
            .map(|column| {
                column
                    .into_iter()
                    .map(|group| {
                        group
                            .items
                            .into_iter()
                            .map(|item| {
                                items.push(item);
                                items.len() - 1
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();

        let mut app = App {
            core,
            tab: Tab::Shortcuts,
            shortcuts_config,
            comp_config,
            items,
            columns,
            custom,
            defaults,
            snapping,
            gap,
            min_gap,
            recording: None,
            notice: None,
            screenshot_dir: std::env::var_os("SNAPFIT_SCREENSHOT_DIR").map(PathBuf::from),
        };
        app.set_header_title("Snapfit".into());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("Snapfit".into(), id),
            None => Task::none(),
        };
        let screenshots = if app.screenshot_dir.is_some() {
            // Show the defaults, not the user's own choices. Nothing is saved.
            keys::reset_to_defaults(&mut app.custom, &app.defaults, &app.items);
            app.snapping = SnappingConfig::default();
            app.gap = 8.max(app.min_gap);
            Task::done(cosmic::Action::App(Message::ScreenshotTab(0)))
        } else {
            Task::none()
        };
        (app, Task::batch([title, screenshots]))
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        match message {
            Message::SelectTab(tab) => {
                self.tab = tab;
                if self.recording.is_some() {
                    return self.stop_recording();
                }
            }
            Message::Record(index) => {
                self.recording = Some(index);
                self.notice = None;
                // Let this window see shortcuts the desktop would otherwise act on.
                return keyboard_shortcuts_inhibit::inhibit_shortcuts(true).discard();
            }
            Message::CancelRecording => return self.stop_recording(),
            Message::KeyPressed(key, location, modifiers) => {
                return self.record_key(key, location, modifiers);
            }
            Message::Clear(index) => {
                keys::clear(&mut self.custom, &self.defaults, &self.items[index].action);
                self.save_shortcuts();
            }
            Message::DismissNotice => self.notice = None,
            Message::DragToSnap(enabled) => {
                self.snapping.drag_to_snap = enabled;
                self.save_snapping();
            }
            Message::ZoneTarget(zone, index) => {
                zone.set(&mut self.snapping.zones, TARGETS[index].0);
                self.save_snapping();
            }
            Message::CycleSizes(enabled) => {
                self.snapping.cycle_sizes = enabled;
                self.save_snapping();
            }
            Message::AlmostMaximize(percent) => {
                self.snapping.almost_maximize_percent = percent;
                self.save_snapping();
            }
            Message::DoubleClickMaximize(enabled) => {
                self.snapping.double_click_maximize = enabled;
                self.save_snapping();
            }
            Message::Gap(gap) => {
                self.gap = gap.max(self.min_gap);
                set_gap(self.gap);
            }
            Message::ScreenshotTab(n) => return self.screenshot_tab(n),
            Message::SaveScreenshot(n, shot) => {
                if let Err(why) = self.save_screenshot(n, &shot) {
                    tracing::error!(?why, "failed to save screenshot");
                }
                return Task::done(cosmic::Action::App(Message::ScreenshotTab(n + 1)));
            }
            Message::RestoreDefaults => {
                keys::reset_to_defaults(&mut self.custom, &self.defaults, &self.items);
                self.snapping = SnappingConfig::default();
                self.save_shortcuts();
                self.save_snapping();
                self.notice =
                    Some("Restored the default shortcuts, snap areas and settings.".into());
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();

        let tab = |label: &'static str, icon: &'static str, tab: Tab| -> Element<'_, Message> {
            let icon = widget::icon::from_name(icon);
            if self.tab == tab {
                widget::button::suggested(label).leading_icon(icon).into()
            } else {
                widget::button::text(label)
                    .leading_icon(icon)
                    .on_press(Message::SelectTab(tab))
                    .into()
            }
        };
        let tabs = widget::flex_row(vec![
            tab(
                "Keyboard Shortcuts",
                "input-keyboard-symbolic",
                Tab::Shortcuts,
            ),
            tab("Snap Areas", "view-grid-symbolic", Tab::SnapAreas),
            tab("Settings", "emblem-system-symbolic", Tab::Settings),
        ])
        .column_spacing(spacing.space_xxs)
        .row_spacing(spacing.space_xxs);

        let mut content = widget::column::with_capacity(3)
            .spacing(spacing.space_m)
            .push(
                widget::container(tabs)
                    .width(Length::Fill)
                    .center_x(Length::Fill),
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

        content = content.push(match self.tab {
            Tab::Shortcuts => self.shortcuts_view(),
            Tab::SnapAreas => self.snap_areas_view(),
            Tab::Settings => self.settings_view(),
        });

        widget::scrollable(widget::container(content).width(Length::Fill).padding([
            spacing.space_s,
            spacing.space_l,
            spacing.space_l,
            spacing.space_l,
        ]))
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
    fn shortcuts_view(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        let mut columns = Vec::with_capacity(2);
        for groups in &self.columns {
            let mut column = widget::column::with_capacity(groups.len() * 2)
                .spacing(spacing.space_xs)
                .width(Length::Fill);
            for (n, group) in groups.iter().enumerate() {
                if n > 0 {
                    column = column.push(widget::divider::horizontal::default());
                }
                for &index in group {
                    column = column.push(self.shortcut_row(index));
                }
            }
            columns.push(column.into());
        }
        // side by side when there is room, stacked when the window is narrow
        let columns = widget::flex_row(columns)
            .column_spacing(spacing.space_l)
            .row_spacing(spacing.space_m)
            .min_item_width(420.0)
            .width(Length::Fill);
        widget::column::with_capacity(2)
            .spacing(spacing.space_m)
            .push(columns)
            .push(widget::text::caption(
                "Click a shortcut, then press the keys. Escape cancels. \
                 Alt is the Option key on Apple keyboards. Shortcuts act on floating windows.",
            ))
            .into()
    }

    fn shortcut_row(&self, index: usize) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        let item = &self.items[index];
        let bindings = keys::bindings_for(&self.custom, &self.defaults, &item.action);

        let field: Element<'_, Message> = if self.recording == Some(index) {
            widget::button::suggested("Press keys…")
                .on_press(Message::CancelRecording)
                .into()
        } else {
            let button = match bindings.as_slice() {
                // no shortcut yet: accent-colored text, no fill
                [] => widget::button::text("Record shortcut")
                    .class(cosmic::theme::Button::Link)
                    .on_press(Message::Record(index)),
                [only] => {
                    widget::button::standard(keys::compact(only)).on_press(Message::Record(index))
                }
                [first, rest @ ..] => {
                    widget::button::standard(format!("{} +{}", keys::compact(first), rest.len()))
                        .on_press(Message::Record(index))
                }
            };
            if bindings.len() > 1 {
                // show every shortcut for the action on hover
                let all = bindings
                    .iter()
                    .map(keys::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                widget::tooltip(
                    button,
                    widget::text::caption(all),
                    widget::tooltip::Position::Top,
                )
                .into()
            } else {
                button.into()
            }
        };

        widget::row::with_capacity(4)
            .spacing(spacing.space_xs)
            .align_y(Alignment::Center)
            .push(icon(item.icon))
            .push(widget::text::body(item.label).width(Length::Fill))
            .push(field)
            .push(clear_button(index, !bindings.is_empty()))
            .into()
    }

    fn snap_areas_view(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        let zone = |zone: Zone| -> Element<'_, Message> {
            let target = zone.get(&self.snapping.zones);
            let selected = TARGETS.iter().position(|(t, _)| *t == target);
            widget::column::with_capacity(2)
                .spacing(spacing.space_xxs)
                .width(Length::Fill)
                .push(widget::text::caption(zone.label()))
                .push(
                    widget::dropdown(&TARGET_LABELS[..], selected, move |index| {
                        Message::ZoneTarget(zone, index)
                    })
                    .width(Length::Fill),
                )
                .into()
        };
        let screen = widget::container(
            widget::text::caption("Drag a window to an edge or corner of the screen")
                .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(110.0))
        .padding(spacing.space_s)
        .center_x(Length::Fill)
        .center_y(Length::Fixed(110.0))
        .class(cosmic::theme::Container::Card);

        widget::column::with_capacity(3)
            .spacing(spacing.space_l)
            .push(
                settings::section().add(
                    settings::item::builder("Snap windows by dragging")
                        .description("Drop a floating window at a screen edge or corner to snap it")
                        .toggler(self.snapping.drag_to_snap, Message::DragToSnap),
                ),
            )
            .push(
                widget::column::with_capacity(3)
                    .spacing(spacing.space_m)
                    .push(row3([
                        zone(Zone::TopLeft),
                        zone(Zone::Top),
                        zone(Zone::TopRight),
                    ]))
                    .push(row3([zone(Zone::Left), screen.into(), zone(Zone::Right)]))
                    .push(row3([
                        zone(Zone::BottomLeft),
                        zone(Zone::Bottom),
                        zone(Zone::BottomRight),
                    ])),
            )
            .into()
    }

    fn settings_view(&self) -> Element<'_, Message> {
        let spacing = cosmic::theme::spacing();
        let percent = self.snapping.almost_maximize_percent;
        let slider_row = |slider: Element<'static, Message>, value: String| {
            widget::row::with_capacity(2)
                .spacing(spacing.space_s)
                .align_y(Alignment::Center)
                .push(slider)
                .push(widget::text::body(value).width(Length::Fixed(48.0)))
        };
        widget::column::with_capacity(3)
            .spacing(spacing.space_l)
            .push(
                settings::section()
                    .title("Windows")
                    .add(
                        settings::item::builder("Gaps between windows")
                            .description("Space around snapped and tiled windows")
                            .flex_control(slider_row(
                                widget::slider(self.min_gap..=40, self.gap, Message::Gap)
                                    .width(Length::Fixed(180.0))
                                    .into(),
                                format!("{} px", self.gap),
                            )),
                    )
                    .add(
                        settings::item::builder("Double-click a title bar to maximize or restore")
                            .description(
                                "For windows with COSMIC title bars. Apps that draw their own \
                                 title bar decide this themselves.",
                            )
                            .toggler(
                                self.snapping.double_click_maximize,
                                Message::DoubleClickMaximize,
                            ),
                    ),
            )
            .push(
                settings::section()
                    .title("Shortcuts")
                    .add(
                        settings::item::builder("Repeat a half shortcut to cycle its size")
                            .description(
                                "Left, Right and Center Half go ½ → ⅔ → ⅓ when pressed again",
                            )
                            .toggler(self.snapping.cycle_sizes, Message::CycleSizes),
                    )
                    .add(
                        settings::item::builder("Almost Maximize size")
                            .description("How much of the screen Almost Maximize fills")
                            .flex_control(slider_row(
                                widget::slider(50..=100, percent, Message::AlmostMaximize)
                                    .width(Length::Fixed(180.0))
                                    .into(),
                                format!("{percent}%"),
                            )),
                    ),
            )
            .push(
                settings::section().title("Defaults").add(
                    settings::item::builder("Restore defaults")
                        .description(
                            "Put back the default shortcuts, snap areas and settings. \
                             Your other custom shortcuts are kept.",
                        )
                        .flex_control(
                            widget::button::destructive("Restore")
                                .on_press(Message::RestoreDefaults),
                        ),
                ),
            )
            .into()
    }

    fn record_key(
        &mut self,
        key: Key,
        location: Location,
        modifiers: Modifiers,
    ) -> Task<cosmic::Action<Message>> {
        let Some(index) = self.recording else {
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
            self.notice = Some("Add a modifier like Ctrl, Alt or Super to that key.".into());
            return Task::none();
        }

        let shown = keys::display(&binding);
        let action = self.items[index].action.clone();
        let displaced = keys::assign(&mut self.custom, &self.defaults, &action, binding);
        self.notice =
            displaced.map(
                |other| match self.items.iter().find(|item| item.action == other) {
                    Some(item) => format!(
                        "{shown} moved here from {}, which has no shortcut now.",
                        item.label
                    ),
                    None => format!(
                        "{shown} was a system shortcut ({other:?}). This now takes priority."
                    ),
                },
            );
        self.save_shortcuts();
        self.stop_recording()
    }

    /// The tabs screenshot mode photographs, with their file names.
    const SCREENSHOTS: [(Tab, &'static str); 3] = [
        (Tab::Shortcuts, "shortcuts.png"),
        (Tab::SnapAreas, "snap-areas.png"),
        (Tab::Settings, "settings.png"),
    ];

    fn screenshot_tab(&mut self, n: usize) -> Task<cosmic::Action<Message>> {
        let (Some((tab, _)), Some(id)) = (Self::SCREENSHOTS.get(n), self.core.main_window_id())
        else {
            return cosmic::iced::exit();
        };
        self.tab = *tab;
        // give the window a moment to draw the tab before taking the picture
        Task::future(tokio::time::sleep(Duration::from_millis(800)))
            .then(move |()| cosmic::iced::window::screenshot(id))
            .map(move |shot| cosmic::Action::App(Message::SaveScreenshot(n, shot)))
    }

    fn save_screenshot(
        &self,
        n: usize,
        shot: &cosmic::iced::window::Screenshot,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(dir) = &self.screenshot_dir else {
            return Ok(());
        };
        std::fs::create_dir_all(dir)?;
        let path = dir.join(Self::SCREENSHOTS[n].1);
        let file = io::BufWriter::new(std::fs::File::create(&path)?);
        let mut encoder = png::Encoder::new(file, shot.size.width, shot.size.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&shot.rgba)?;
        println!("saved {}", path.display());
        Ok(())
    }

    fn stop_recording(&mut self) -> Task<cosmic::Action<Message>> {
        self.recording = None;
        keyboard_shortcuts_inhibit::inhibit_shortcuts(false).discard()
    }

    fn save_shortcuts(&self) {
        if let Some(config) = &self.shortcuts_config
            && let Err(why) = config.set("custom", self.custom.clone())
        {
            tracing::error!(?why, "failed to write the shortcuts config");
        }
    }

    fn save_snapping(&self) {
        if let Some(config) = &self.comp_config
            && let Err(why) = config.set("snapping", self.snapping)
        {
            tracing::error!(?why, "failed to write the snapping config");
        }
    }
}

fn read_or_default<T: Default + serde::de::DeserializeOwned>(
    config: &cosmic_config::Config,
    key: &str,
) -> T {
    match config.get::<T>(key) {
        Ok(value) => value,
        Err(cosmic_config::Error::NotFound) => T::default(),
        Err(cosmic_config::Error::GetKey(_, why)) if why.kind() == io::ErrorKind::NotFound => {
            T::default()
        }
        Err(why) => {
            tracing::error!(?why, key, "cannot read config, using defaults");
            T::default()
        }
    }
}

/// Set the gap between windows in both the dark and light COSMIC themes, the
/// way COSMIC Settings does. The compositor applies it right away.
fn set_gap(gap: u32) {
    for config in [ThemeBuilder::dark_config(), ThemeBuilder::light_config()]
        .into_iter()
        .flatten()
    {
        let builder = ThemeBuilder::get_entry(&config).unwrap_or_else(|(_, b)| b);
        if let Err(why) = builder.clone().set_gaps(&config, (builder.gaps.0, gap)) {
            tracing::error!(?why, "failed to save the gap in the theme builder");
        }
    }
    for config in [Theme::dark_config(), Theme::light_config()]
        .into_iter()
        .flatten()
    {
        let theme = Theme::get_entry(&config).unwrap_or_else(|(_, t)| t);
        if let Err(why) = theme.clone().set_gaps(&config, (theme.gaps.0, gap)) {
            tracing::error!(?why, "failed to save the gap in the theme");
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

/// Three cells side by side, for the snap area layout.
fn row3<'a>(cells: [Element<'a, Message>; 3]) -> Element<'a, Message> {
    let spacing = cosmic::theme::spacing();
    // side by side when there is room, stacked when the window is narrow
    widget::flex_row(cells.into())
        .column_spacing(spacing.space_m)
        .row_spacing(spacing.space_s)
        .min_item_width(200.0)
        .width(Length::Fill)
        .into()
}

fn clear_button<'a>(index: usize, enabled: bool) -> Element<'a, Message> {
    widget::button::icon(widget::icon::from_name("window-close-symbolic"))
        .tooltip("Remove shortcut")
        .on_press_maybe(enabled.then_some(Message::Clear(index)))
        .into()
}

/// The small picture at the start of a row: a screen with the area lit,
/// or a themed icon.
fn icon<'a>(icon: Icon) -> Element<'a, Message> {
    const W: f32 = 30.0;
    const H: f32 = 20.0;
    match icon {
        Icon::Named(name) => widget::container(widget::icon::from_name(name).size(16))
            .width(Length::Fixed(W))
            .height(Length::Fixed(H))
            .center_x(Length::Fixed(W))
            .center_y(Length::Fixed(H))
            .into(),
        Icon::Area(x, y, w, h) => {
            // inside a 1px border and 2px padding
            let (inner_w, inner_h) = (W - 6.0, H - 6.0);
            let unit = |n: u16, size: f32| f32::from(n) * size / 12.0;
            let lit = widget::container(widget::Space::new())
                .width(Length::Fixed(unit(w, inner_w)))
                .height(Length::Fixed(unit(h, inner_h)))
                .class(cosmic::theme::Container::custom(|theme| {
                    widget::container::Style {
                        background: Some(
                            cosmic::iced::Color::from(theme.cosmic().accent_color()).into(),
                        ),
                        border: cosmic::iced::Border {
                            radius: 1.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                }));
            let placed = widget::column::with_capacity(2)
                .push(widget::Space::new().height(Length::Fixed(unit(y, inner_h))))
                .push(
                    widget::row::with_capacity(2)
                        .push(widget::Space::new().width(Length::Fixed(unit(x, inner_w))))
                        .push(lit),
                );
            widget::container(placed)
                .width(Length::Fixed(W))
                .height(Length::Fixed(H))
                .padding(2)
                .class(cosmic::theme::Container::custom(|theme| {
                    widget::container::Style {
                        border: cosmic::iced::Border {
                            color: cosmic::iced::Color::from(theme.cosmic().on_bg_color()),
                            width: 1.0,
                            radius: 3.0.into(),
                        },
                        ..Default::default()
                    }
                }))
                .into()
        }
    }
}
