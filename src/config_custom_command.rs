//! Custom browser command configuration.
//!
//! This module manages the persistence of user-defined executable paths for
//! different browsers, allowing WebSynap to launch browsers from non-standard
//! installation locations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// The filename for custom commands configuration.
const CUSTOM_COMMAND_FILE: &str = "customcommand.toml";

/// Configuration structure for custom browser commands.
#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct CustomCommandConfig {
    /// Map of browser IDs to custom command paths.
    ///
    /// Key: browser ID (e.g., "chrome", "firefox", "brave").
    /// Value: absolute path to the executable.
    #[serde(default)]
    pub commands: HashMap<String, String>,
}

impl CustomCommandConfig {
    /// Determines the configuration directory path based on the operating system.
    ///
    /// # Returns
    ///
    /// A [`PathBuf`] pointing to the application's configuration folder.
    fn get_config_dir() -> PathBuf {
        let base_config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));

        let config_dir = base_config_dir.join("websynap");
        fs::create_dir_all(&config_dir).ok();
        config_dir
    }

    /// Returns the full path to the custom commands configuration file.
    ///
    /// # Returns
    ///
    /// A [`PathBuf`] pointing to `customcommand.toml`.
    fn get_config_path() -> PathBuf {
        Self::get_config_dir().join(CUSTOM_COMMAND_FILE)
    }

    /// Loads custom commands from the configuration file on disk.
    ///
    /// If the file is missing, it creates a new one with default empty values.
    ///
    /// # Returns
    ///
    /// A [`CustomCommandConfig`] instance loaded from disk or a default
    /// instance if loading fails.
    pub fn load() -> Self {
        let path = Self::get_config_path();

        match fs::read_to_string(&path) {
            Ok(contents) => toml::from_str(&contents).unwrap_or_else(|e| {
                eprintln!(
                    "[WARNING CUSTOM_COMMAND] Error parsing custom commands config at {}: {e}",
                    path.display()
                );
                Self::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let default_config = Self::default();
                default_config.save().ok();
                default_config
            }
            Err(e) => {
                eprintln!("[WARNING CUSTOM_COMMAND] Error reading custom commands config: {e}");
                Self::default()
            }
        }
    }

    /// Saves the current custom commands configuration to disk in TOML format.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on success, or a boxed error if serialization or
    /// writing fails.
    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        let path = Self::get_config_path();
        let toml_string = toml::to_string_pretty(self)?;
        fs::write(path, toml_string)?;
        Ok(())
    }

    /// Sets or removes a custom command for a specific browser.
    ///
    /// # Parameters
    ///
    /// * `browser_id`: The unique identifier for the browser (e.g., "chrome").
    /// * `command`: The custom path string. If the string is empty, the entry
    ///   is removed from the configuration.
    pub fn set_command(&mut self, browser_id: &str, command: String) {
        if command.is_empty() {
            self.commands.remove(browser_id);
        } else {
            self.commands.insert(browser_id.to_string(), command);
        }
    }

    /// Retrieves the custom command path for a specific browser.
    ///
    /// # Parameters
    ///
    /// * `browser_id`: The unique identifier for the browser.
    ///
    /// # Returns
    ///
    /// Returns `Some(&String)` if a path exists, or `None` otherwise.
    pub fn get_command(&self, browser_id: &str) -> Option<&String> {
        self.commands.get(browser_id)
    }

    /// Retrieves the custom command path as a string slice.
    ///
    /// # Parameters
    ///
    /// * `browser_id`: The unique identifier for the browser.
    ///
    /// # Returns
    ///
    /// The configured command path or an empty string slice if no path is set.
    pub fn get_command_or_empty(&self, browser_id: &str) -> &str {
        self.commands
            .get(browser_id)
            .map(|s| s.as_str())
            .unwrap_or("")
    }
}
