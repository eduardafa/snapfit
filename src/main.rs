// SPDX-License-Identifier: GPL-3.0-only

//! Cosmic Snap: Rectangle-style window snapping shortcuts for COSMIC.
//!
//! The snapping itself happens in the compositor (cosmic-comp, rectangle-snapping
//! branch). This app is the preferences window for its shortcuts.

mod app;
mod positions;
mod shortcuts;

fn main() -> cosmic::iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "warn".into()),
        )
        .init();

    let settings = cosmic::app::Settings::default()
        .size(cosmic::iced::Size::new(560.0, 720.0))
        .size_limits(cosmic::iced::Limits::NONE.min_width(400.0).min_height(300.0));

    cosmic::app::run::<app::App>(settings, ())
}
