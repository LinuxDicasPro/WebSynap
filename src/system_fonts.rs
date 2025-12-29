//! This module provides utilities for detecting and parsing system font configurations.
//!
//! It aims to integrate the application visually with the user's desktop environment
//! by attempting to read global font preferences from Qt and GTK configuration files,
//! primarily on Linux systems.

use iced::Settings;
use std::path::PathBuf;

/// Represents the detected or default system font configuration for the application.
///
/// This struct holds the font family name and the calculated font size in points/pixels,
/// allowing the Iced UI to match the host system's typography.
#[derive(Debug, Clone)]
pub struct SystemFont {
    /// The font family name (e.g., "Noto Sans", "Ubuntu", or Iced's default "SansSerif").
    pub family: String,
    /// The calculated font size, based on system settings or Iced defaults.
    pub size: f32,
}

impl Default for SystemFont {
    /// Returns the default font settings based on Iced's standard configuration.
    ///
    /// # Behavior
    ///
    /// This method avoids "magic numbers" for the font family by querying the
    /// internal `iced::Settings::default()` values. The size is derived from
    /// Iced's default text size (typically 16.0) minus a fixed offset of 4.0
    /// to maintain the application's specific design proportions.
    ///
    /// # Returns
    ///
    /// A new instance of [`SystemFont`] initialized with Iced's fallback values.
    fn default() -> Self {
        let settings = Settings::default();

        Self {
            family: format!("{:?}", settings.default_font.family),
            size: settings.default_text_size.0 - 4.0,
        }
    }
}

impl SystemFont {
    /// Detects the system font configuration based on the current operating system.
    ///
    /// # Behavior
    ///
    /// * **Linux**: Prioritizes reading Qt settings (`Trolltech.conf`), then GTK3
    ///   settings (`settings.ini`). If both detections fail or files are missing,
    ///   it falls back to [`SystemFont::default`].
    /// * **Other OS**: Directly returns [`SystemFont::default`].
    ///
    /// # Returns
    ///
    /// A [`SystemFont`] instance containing the detected system preferences.
    pub fn detect() -> Self {
        #[cfg(target_os = "linux")]
        {
            Self::detect_linux()
        }

        #[cfg(not(target_os = "linux"))]
        {
            Self::default()
        }
    }

    /// Internal logic for font detection on Linux environments.
    #[cfg(target_os = "linux")]
    fn detect_linux() -> Self {
        if let Some(font) = Self::read_qt_settings() {
            println!("[DEBUG SYSTEM_FONT] Qt font detected: {} {}pt", font.family, font.size);
            return font;
        }

        if let Some(font) = Self::read_gtk3_settings() {
            println!("[DEBUG SYSTEM_FONT] GTK3 font detected: {} {}pt", font.family, font.size);
            return font;
        }

        println!("[DEBUG SYSTEM_FONT] Using Iced default font...");
        Self::default()
    }

    /// Attempts to locate and parse Qt global font settings.
    ///
    /// # Behavior
    ///
    /// Searches for `Trolltech.conf` in standard XDG locations and parses the
    /// `[General]` or `[Qt]` sections for the `font` key.
    ///
    /// # Returns
    ///
    /// `Some(SystemFont)` if a valid Qt font configuration is found, `None` otherwise.
    #[cfg(target_os = "linux")]
    fn read_qt_settings() -> Option<Self> {
        use std::fs;
        let possible_paths = vec![
            dirs::home_dir().map(|h| h.join(".config/Trolltech.conf")),
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .map(|p| p.join("Trolltech.conf")),
        ];

        for path_opt in possible_paths {
            if let Some(path) = path_opt {
                if path.exists() {
                    if let Ok(contents) = fs::read_to_string(&path) {
                        let mut current_section = String::new();

                        for line in contents.lines() {
                            let line = line.trim();
                            if line.starts_with('[') && line.ends_with(']') {
                                current_section = line.to_string();
                                continue;
                            }

                            if (current_section == "[General]"
                                || current_section == "[Qt]"
                                || current_section == "[qt]")
                                && line.starts_with("font=")
                            {
                                if let Some(value) = line.strip_prefix("font=") {
                                    if let Some(font) = Self::parse_qt_font_string(value) {
                                        return Some(font);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        None
    }

    /// Attempts to locate and parse GTK3 global font settings.
    ///
    /// # Behavior
    ///
    /// Reads `gtk-3.0/settings.ini` and looks for the `gtk-font-name` property.
    ///
    /// # Returns
    ///
    /// `Some(SystemFont)` if a valid GTK font configuration is found, `None` otherwise.
    #[cfg(target_os = "linux")]
    fn read_gtk3_settings() -> Option<Self> {
        use std::fs;
        let config_path = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
            .map(|p| p.join("gtk-3.0").join("settings.ini"))?;

        if !config_path.exists() {
            return None;
        }

        let contents = fs::read_to_string(&config_path).ok()?;
        for line in contents.lines() {
            let line = line.trim();
            if line.starts_with("gtk-font-name") {
                if let Some(value) = line.split('=').nth(1) {
                    let value = value.trim();
                    return Self::parse_gtk_font_string(value);
                }
            }
        }

        None
    }

    /// Parses a raw Qt font string into a [`SystemFont`] instance.
    ///
    /// # Behavior
    ///
    /// Qt font strings are typically formatted as comma-separated values:
    /// `"FamilyName, PointSize, Weight, ..."`. This function extracts the first
    /// (FamilyName) and second (PointSize) values.
    ///
    /// # Parameters
    ///
    /// * `font_str`: The raw font configuration string from a Qt configuration file.
    ///
    /// # Returns
    ///
    /// `Some(SystemFont)` if the family and size are successfully parsed; `None` otherwise.
    fn parse_qt_font_string(font_str: &str) -> Option<Self> {
        let parts: Vec<&str> = font_str.split(',').collect();

        if parts.len() < 2 {
            return None;
        }

        let family = parts[0].trim().to_string();
        let size = parts[1].trim().parse::<f32>().ok()?;

        if family.is_empty() || size <= 0.0 {
            return None;
        }

        Some(Self { family, size })
    }

    /// Parses a raw GTK font string into a [`SystemFont`] instance.
    ///
    /// # Behavior
    ///
    /// GTK strings are usually space-separated: `"Family Name Size"`. This function
    /// treats the last token as the font size and all preceding tokens as the font family name.
    ///
    /// # Parameters
    ///
    /// * `font_str`: The raw font configuration string from a GTK configuration file.
    ///
    /// # Returns
    ///
    /// `Some(SystemFont)` if the family and size are successfully parsed; `None` otherwise.
    fn parse_gtk_font_string(font_str: &str) -> Option<Self> {
        let font_str = font_str.trim();
        let parts: Vec<&str> = font_str.split_whitespace().collect();

        if parts.is_empty() {
            return None;
        }

        let size = parts.last()?.parse::<f32>().ok()?;
        let family = parts[..parts.len() - 1].join(" ");

        if family.is_empty() {
            return None;
        }

        Some(Self { family, size })
    }
}
