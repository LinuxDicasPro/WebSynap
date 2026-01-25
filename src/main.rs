//! The main entry point for the WebSynap application.
//!
//! This module initializes the Iced framework, sets up the basic window
//! configuration, and configures the default application font to use the
//! detected system font.

mod app;
mod browser_option;
mod config;
mod config_models;
mod context_menu_position;
mod desktop_shortcuts;
mod icon_downloader;
mod icons;
mod messages;
mod rclone_manager;
mod recovery_manager;
mod state;
mod styles;
mod sync_manager;
mod system_fonts;
mod update;
mod view;

use app::WebSynap;
use iced::{Font, Pixels, Settings, Size, application, window};
use iced::window::Position;
use image::load_from_memory;

/// The embedded application icon bytes.
const ICON_BYTES: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/websynap.png"));

/// Initializes and runs the WebSynap application.
///
/// This function performs the following setup steps:
/// 1. Detects the system font for native styling.
/// 2. Decode the embedded application icon.
/// 3. Configure the Iced application window settings (size, transparency, icon).
/// 4. Sets global application settings like default font and antialiasing.
///
/// # Returns
///
/// An `iced::Result` which is `Ok` if the application exits normally,
/// or an error if initialization or execution fails.
fn main() -> iced::Result {
    let system_font = &styles::SYSTEM_FONT;

    let icon_data = load_from_memory(ICON_BYTES)
        .map(|img| {
            let rgba = img.into_rgba8();
            let (width, height) = rgba.dimensions();
            (rgba.into_raw(), width, height)
        })
        .map_err(|e| {
            eprintln!("Failed to load embedded icon: {}", e);
            e
        })
        .ok();

    let ico = if let Some((rgba, width, height)) = icon_data {
        match window::icon::from_rgba(rgba, width, height) {
            Ok(icon) => Some(icon),
            Err(e) => {
                eprintln!("Failed to create window icon: {}", e);
                None
            }
        }
    } else {
        None
    };

    application(WebSynap::new, WebSynap::update, WebSynap::view)
        .title("WebSynap")
        .subscription(WebSynap::subscription)
        .window(window::Settings {
            level: window::Level::Normal,
            position: Position::Centered,
            size: Size::new(850.0, 450.0),
            min_size: Some(Size::new(600.0, 400.0)),
            icon: ico,
            transparent: false,
            exit_on_close_request: true,
            ..Default::default()
        })
        .settings(Settings {
            id: Some(String::from("websynap")),
            default_text_size: Pixels(styles::font_size()),
            default_font: Font::with_name(&system_font.family),
            antialiasing: true,
            ..Default::default()
        })
        .run()
}
