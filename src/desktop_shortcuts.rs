//! Module for managing Linux desktop shortcuts (.desktop files).
//!
//! This module handles the creation, removal, and menu integration of web
//! applications. It manages XDG-compliant menu categories, browser profile
//! isolation for webapps, and desktop database updates.

use crate::browser_option::{
    CHROMIUM_BASED, EPIPHANY_BASED, FALKON_BASED, FIREFOX_BASED, find_binary, get_profile_dir,
    sanitize_filename, selected_browser,
};
use crate::config::Config;
use crate::icon_downloader;
use std::error::Error;
use std::path::PathBuf;
use std::process::Command;
use std::{fs, os};

/// Manages desktop shortcuts and menu integration for web applications.
pub struct DesktopShortcuts;

impl DesktopShortcuts {
    /// Retrieves the internal storage directory for WebSynap desktop files.
    ///
    /// # Returns
    ///
    /// A `PathBuf` pointing to `~/.config/websynap/desktops`.
    fn get_custom_storage_dir() -> Result<PathBuf, Box<dyn Error>> {
        let config_dir = Config::get_base_config_dir().join("desktops");

        fs::create_dir_all(&config_dir)?;
        Ok(config_dir)
    }

    /// Retrieves the system's local applications' directory.
    ///
    /// # Returns
    ///
    /// A `PathBuf` pointing to `~/.local/share/applications`.
    fn get_applications_dir() -> Result<PathBuf, Box<dyn Error>> {
        let data_dir = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
            .ok_or("Could not determine XDG data directory")?;

        let apps_dir = data_dir.join("applications");
        fs::create_dir_all(&apps_dir)?;
        Ok(apps_dir)
    }

    /// Retrieves the directory for custom desktop menu definitions.
    ///
    /// # Returns
    ///
    /// A `PathBuf` pointing to `~/.local/share/desktop-directories`.
    fn get_desktop_directories_dir() -> Result<PathBuf, Box<dyn Error>> {
        let data_dir = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
            .ok_or("Could not determine XDG data directory")?;

        let dir_path = data_dir.join("desktop-directories");
        fs::create_dir_all(&dir_path)?;
        Ok(dir_path)
    }

    /// Retrieves the directory for merged menu configurations.
    ///
    /// # Returns
    ///
    /// A `PathBuf` pointing to `~/.config/menus/applications-merged`.
    fn get_config_menus_dir() -> Result<PathBuf, Box<dyn Error>> {
        let config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
            .ok_or("Could not determine XDG config directory")?;

        let dir_path = config_dir.join("menus").join("applications-merged");
        fs::create_dir_all(&dir_path)?;
        Ok(dir_path)
    }

    /// Configures the "WebApps" category in the system application menu.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the category definition and menu integration files were managed.
    fn setup_menu_category() -> Result<(), Box<dyn Error>> {
        let dir_path = Self::get_desktop_directories_dir()?;
        let directory_file_path = dir_path.join("X-WebApps.directory");

        let directory_content = r#"[Desktop Entry]
Version=1.0
Type=Directory
Name=WebApps
Comment=Collection of Web Applications and Custom Shortcuts
Icon=web-browser
"#;

        if !directory_file_path.exists() {
            fs::write(&directory_file_path, directory_content)?;
            println!(
                "[DEBUG DESKTOP_SHORTCUTS] Category definition file 'X-WebApps.directory' created: {}",
                directory_file_path.display()
            );
        }

        let menus_dir = Self::get_config_menus_dir()?;
        let menu_file_path = menus_dir.join("WebApps.menu");

        let menu_content = r#"<!DOCTYPE Menu PUBLIC "-//freedesktop//DTD Menu 1.0//EN"
 "https://www.freedesktop.org/standards/menu-spec/1.0/menu.dtd">
<Menu>
  <Name>Applications</Name>
  <MergeFile type="parent">applications.menu</MergeFile>

  <Menu>
    <Name>WebApps</Name>
    <Directory>X-WebApps.directory</Directory>

    <Include>
      <Category>X-WebApps</Category>
    </Include>
  </Menu>

</Menu>"#;

        if !menu_file_path.exists() {
            fs::write(&menu_file_path, menu_content)?;
            println!(
                "[DEBUG DESKTOP_SHORTCUTS] Menu integration file 'WebApps.menu' created: {}",
                menu_file_path.display()
            );
        }

        Ok(())
    }

    /// Refreshes the system desktop and menu caches.
    fn update_desktop_cache() {
        println!("[DEBUG DESKTOP_SHORTCUTS] Updating desktop database and menus...");
        if let Ok(path) = Self::get_applications_dir() {
            if let Some(path_str) = path.to_str() {
                Command::new("update-desktop-database")
                    .arg(path_str)
                    .status()
                    .ok();
            }
        }
        Command::new("update-menus").status().ok();
    }

    /// Constructs the execution command for the .desktop entry.
    ///
    /// # Parameters
    ///
    /// * `browser_id`: The unique identifier for the browser type.
    /// * `url`: The destination web address.
    /// * `is_webapp`: If `true`, configure the command for standalone window mode.
    /// * `codename`: A sanitized version of the title used for profile directory naming.
    /// * `binary`: The resolved path to the browser executable.
    /// * `custom_base`: The engine identifier (Chromium or Firefox) used when the browser is "custom".
    ///
    /// # Behavior
    ///
    /// * **Fallback**: If the binary is `xdg-open`, it returns a simple open command.
    /// * **Chromium**: In WebApp mode, it injects `--app`, `--class`, and `--user-data-dir`.
    /// * **Firefox**: In WebApp mode, it wraps the command in `sh -c` to properly handle
    ///   the `--profile` and `--no-remote` flags.
    ///
    /// # Returns
    ///
    /// A `Result` containing the formatted command string suitable for the `Exec` field in a .desktop file.
    fn build_exec_command(
        browser_id: &str,
        url: &str,
        is_webapp: bool,
        codename: &str,
        binary: &str,
        custom_base: u32,
    ) -> Result<String, Box<dyn Error>> {
        if binary.contains("xdg-open") {
            println!("[DEBUG DESKTOP_SHORTCUTS] Using xdg-open fallback. Ignoring engine flags.");
            return Ok(format!("xdg-open \"{}\"", url));
        }

        let engine_based = if browser_id == "custom" {
            custom_base
        } else {
            selected_browser(browser_id)
                .ok_or_else(|| format!("Unknown browser: {}", browser_id))?
                .based
        };

        let profile = get_profile_dir(browser_id, codename)?;

        match engine_based {
            CHROMIUM_BASED => {
                let params = if is_webapp {
                    format!(
                        "--app={} --class=websynap-{} --name=websynap-{} --user-data-dir={} --no-first-run --no-default-browser-check",
                        url, codename, codename, profile
                    )
                } else {
                    format!("{}", url)
                };
                Ok(format!("{} {}", binary, params))
            }
            FIREFOX_BASED => {
                let params = if is_webapp {
                    format!("--new-window {} --profile {} --no-remote", url, profile)
                } else {
                    format!("--new-tab {}", url)
                };
                Ok(format!("sh -c '{} {}'", binary, params))
            }
            FALKON_BASED => {
                let params = if is_webapp {
                    format!("{} --profile={} --no-remote", url, profile)
                } else {
                    format!("\"{}\"", url)
                };
                Ok(format!("{} {}", binary, params))
            }
            EPIPHANY_BASED => {
                let params = if is_webapp {
                    format!("{} --application-mode --profile={}", url, profile)
                } else {
                    format!("\"{}\"", url)
                };
                Ok(format!("{} {}", binary, params))
            }
            _ => Err("Unsupported browser type".into()),
        }
    }

    /// Creates a `.desktop` file and integrates it with the system application menu.
    ///
    /// # Parameters
    ///
    /// * `title`: The human-readable name of the application.
    /// * `url`: The target URL to be opened.
    /// * `browser_id`: The identifier for the browser to be used.
    /// * `is_webapp`: Whether to launch in standalone window mode.
    /// * `custom_command`: An optional path to a specific browser binary.
    /// * `custom_base`: The engine type identifier for custom browser paths.
    ///
    /// # Behavior
    ///
    /// 1. Sanitizes the title to create unique file and profile names.
    /// 2. Resolves the browser binary and builds the specific execution command.
    /// 3. Locates or falls back to a suitable icon from the local cache.
    /// 4. Write the `.desktop` entry to a storage directory.
    /// 5. Sets execution permissions (0755) and creates a symlink in the system's application folder.
    /// 6. Triggers a cache update for the desktop environment.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the shortcut was successfully created and linked.
    pub fn create_shortcut(
        title: &str,
        url: &str,
        browser_id: &str,
        is_webapp: bool,
        custom_command: Option<&str>,
        custom_base: u32,
    ) -> Result<(), Box<dyn Error>> {
        println!(
            "[DEBUG DESKTOP_SHORTCUTS] Creating shortcut for '{}' (Mode: {})",
            title,
            { if is_webapp { "webapp" } else { "normal" } }
        );
        Self::setup_menu_category()?;

        let codename = sanitize_filename(title, false);
        let filename = format!("websynap-{}.desktop", codename);
        let binary = find_binary(custom_command, browser_id)?;

        let custom_storage_path = Self::get_custom_storage_dir()?.join(&filename);
        let system_apps_path = Self::get_applications_dir()?.join(&filename);

        let exec_command =
            Self::build_exec_command(browser_id, url, is_webapp, &codename, &binary, custom_base)?;

        let browser = selected_browser(browser_id)
            .ok_or_else(|| format!("Unknown browser: {}", browser_id))?;

        let icon_path = icon_downloader::get_icon_cache_dir()
            .ok()
            .and_then(|dir| {
                let path = dir.join(format!("{}.png", sanitize_filename(title, true)));
                if path.exists() {
                    println!(
                        "[DEBUG DESKTOP_SHORTCUTS] Icon found in cache: {}",
                        path.display()
                    );
                    Some(path.to_string_lossy().to_string())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| {
                eprintln!(
                    "[WARNING DESKTOP_SHORTCUTS]  Icon file not found for '{}', using fallback",
                    title
                );
                String::from(selected_browser(browser_id).unwrap().fallback)
            });

        let desktop_content = format!(
            r#"[Desktop Entry]
Type=Application
Name={title}
Comment=WebSynap - {title} (using {b})
Exec={exec_command}
Icon={icon_path}
Categories=X-WebApps;
Terminal=false
MimeType=text/html;text/xml;application/xhtml_xml;
Keywords=web;app;browser;{title};
StartupWMClass=websynap-{codename}
StartupNotify=true
X-WebApp-URL={url}
X-WebApp-Browser={browser_id}
"#,
            b = browser.name,
        );

        fs::write(&custom_storage_path, desktop_content)?;
        println!(
            "[DEBUG DESKTOP_SHORTCUTS] Desktop file written to: {}",
            custom_storage_path.display()
        );

        #[cfg(unix)]
        {
            use os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&custom_storage_path)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&custom_storage_path, perms)?;
            println!("[DEBUG DESKTOP_SHORTCUTS] Execution permissions (0755) set.");
        }

        if system_apps_path.exists() || system_apps_path.is_symlink() {
            fs::remove_file(&system_apps_path)?;
        }

        #[cfg(unix)]
        {
            os::unix::fs::symlink(&custom_storage_path, &system_apps_path)?;
            println!(
                "[DEBUG DESKTOP_SHORTCUTS] Symlink created: {} -> {}",
                system_apps_path.display(),
                custom_storage_path.display()
            );
        }

        Self::update_desktop_cache();
        Ok(())
    }

    /// Removes the `.desktop` file and its associated system symlink.
    ///
    /// # Parameters
    ///
    /// * `title`: The display name of the application shortcut to be deleted.
    ///
    /// # Behavior
    ///
    /// It calculates the standard filename based on the title and attempts to
    /// delete both the physical file in storage and the symlink in the
    /// applications' directory.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on successful removal or if the files did not exist.
    pub fn remove_shortcut(title: &str) -> Result<(), Box<dyn Error>> {
        println!(
            "[DEBUG DESKTOP_SHORTCUTS] Attempting to remove shortcut for: {}",
            title
        );
        let filename = format!("websynap-{}.desktop", sanitize_filename(title, false));

        let custom_path = Self::get_custom_storage_dir()?.join(&filename);
        let system_path = Self::get_applications_dir()?.join(&filename);

        if system_path.exists() || system_path.is_symlink() {
            fs::remove_file(&system_path)?;
            println!(
                "[DEBUG DESKTOP_SHORTCUTS] Removed system symlink: {}",
                system_path.display()
            );
        }

        if custom_path.exists() {
            fs::remove_file(&custom_path)?;
            println!(
                "[DEBUG DESKTOP_SHORTCUTS] Removed storage file: {}",
                custom_path.display()
            );
        }

        Self::update_desktop_cache();
        Ok(())
    }

    /// Updates an existing shortcut by recreating it with new parameters.
    ///
    /// # Parameters
    ///
    /// * `old_title`: The current display name used to identify the existing file.
    /// * `new_title`: The new display name for the shortcut.
    /// * `url`: The target URL.
    /// * `browser_id`: The preferred browser identifier.
    /// * `is_webapp`: Launch mode ("normal" or "webapp").
    /// * `custom_command`: Optional custom binary path.
    /// * `custom_base`: The engine type identifier for custom browser paths.
    ///
    /// # Behavior
    ///
    /// This is an atomic-like operation that first removes the old shortcut files
    /// (ignoring errors if they don't exist) and then calls `create_shortcut`
    /// with the updated data.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on successful update.
    pub fn update_shortcut(
        old_title: &str,
        new_title: &str,
        url: &str,
        browser_id: &str,
        is_webapp: bool,
        custom_command: Option<&str>,
        custom_base: u32,
    ) -> Result<(), Box<dyn Error>> {
        println!(
            "[DEBUG DESKTOP_SHORTCUTS] Updating shortcut: '{}' -> '{}'",
            old_title, new_title
        );
        let _ = Self::remove_shortcut(old_title);
        Self::create_shortcut(
            new_title,
            url,
            browser_id,
            is_webapp,
            custom_command,
            custom_base,
        )?;
        Ok(())
    }
}
