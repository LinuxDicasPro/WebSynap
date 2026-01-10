//! Browser configuration and selection logic.
//!
//! This module defines the supported external browsers and provides utilities
//! to identify their engine base (Chromium or Firefox) and locate their
//! executable paths on the system.

use std::error::Error;
use std::path::Path;
use std::process::Command;
use std::{fmt, fs};

/// Constant representing an unspecified or generic browser engine.
pub const UNKNOWN_BASED: u32 = 0;
/// Constant representing a Chromium-based browser engine.
pub const CHROMIUM_BASED: u32 = 1;
/// Constant representing a Firefox-based browser engine.
pub const FIREFOX_BASED: u32 = 2;

/// A static list of available engine types used for UI selection and logic mapping.
pub const ENGINE_OPTIONS: &[EngineOption] = &[
    EngineOption {
        id: CHROMIUM_BASED,
        name: "Chromium Based",
    },
    EngineOption {
        id: FIREFOX_BASED,
        name: "Firefox Based",
    },
];

/// Defines the supported external browser options, including their IDs, display names,
/// and common command line paths used for discovery.
pub const BROWSER_OPTIONS: &[BrowserOption] = &[
    BrowserOption {
        id: "chrome",
        based: CHROMIUM_BASED,
        name: "Google Chrome",
        cmds: &["/usr/bin/google-chrome-stable", "/usr/bin/google-chrome"],
        fallback: "google-chrome-stable",
    },
    BrowserOption {
        id: "firefox",
        based: FIREFOX_BASED,
        name: "Mozilla Firefox",
        cmds: &["/usr/bin/firefox", "/usr/lib/firefox/firefox"],
        fallback: "firefox",
    },
    BrowserOption {
        id: "brave",
        based: CHROMIUM_BASED,
        name: "Brave Browser",
        cmds: &["/usr/bin/brave-browser", "/usr/bin/brave"],
        fallback: "brave-browser",
    },
    BrowserOption {
        id: "custom",
        based: UNKNOWN_BASED,
        name: "Other",
        cmds: &[],
        fallback: "xdg-open",
    },
];

/// Represents a configuration for a supported web browser.
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct BrowserOption {
    /// Unique identifier for the browser (e.g., "chrome").
    pub id: &'static str,
    /// The engine base (Chromium or Firefox).
    pub based: u32,
    /// The human-readable display name.
    pub name: &'static str,
    /// A list of absolute paths where the binary might be located.
    pub cmds: &'static [&'static str],
    /// The default command name used if no absolute path is found.
    pub fallback: &'static str,
}

/// Represents a browser engine type used to determine command line flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineOption {
    /// The numeric ID matching the engine constants.
    pub id: u32,
    /// The human-readable name of the engine.
    pub name: &'static str,
}

impl fmt::Display for EngineOption {
    /// Formats the EngineOption to display its human-readable name.
    ///
    /// # Returns
    ///
    /// A `fmt::Result` indicating the success of the format operation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl fmt::Display for BrowserOption {
    /// Formats the BrowserOption to display its human-readable name.
    ///
    /// # Returns
    ///
    /// A `fmt::Result` indicating the success of the format operation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Finds and returns a clone of the selected browser option based on its ID.
///
/// This function searches through the static [`BROWSER_OPTIONS`] list to find
/// a match for the provided identifier.
///
/// # Parameters
///
/// * `selected_id`: A string slice containing the unique ID of the browser.
///
/// # Returns
///
/// An `Option<BrowserOption>` containing a clone of the found configuration,
/// or `None` if the ID does not match any supported browser.
///
/// # Example
///
/// ```rust
/// let selected = selected_browser("firefox");
/// assert!(selected.is_some());
/// ```
pub fn selected_browser(selected_id: &str) -> Option<BrowserOption> {
    BROWSER_OPTIONS
        .iter()
        .find(|opt| opt.id == selected_id)
        .cloned()
}

/// Attempts to find the browser binary path.
///
/// # Parameters
///
/// * `custom_path`: An optional user-defined path to the browser binary.
/// * `browser_id`: The identifier for the browser (e.g., "chrome", "firefox").
///
/// # Returns
///
/// Returns the absolute path or command name of the binary on success.
pub fn find_binary(custom_path: Option<&str>, browser_id: &str) -> Result<String, Box<dyn Error>> {
    if let Some(path) = custom_path.filter(|s| !s.is_empty()) {
        println!("[DEBUG BROWSER_OPTIONS] Using custom binary path: {}", path);
        return Ok(path.to_string());
    }

    let browser =
        selected_browser(browser_id).ok_or_else(|| format!("Unknown browser: {}", browser_id))?;

    for &cmd in browser.cmds {
        if Path::new(cmd).exists() {
            println!("[DEBUG BROWSER_OPTIONS] Found browser binary at: {}", cmd);
            return Ok(cmd.to_string());
        }
    }

    println!(
        "[DEBUG BROWSER_OPTIONS] Binary not found on disk, using fallback: {}",
        browser.fallback
    );
    Ok(browser.fallback.to_string())
}

/// Sanitizes a string for use as a filename, with an option to convert it to lowercase.
///
/// # Parameters
///
/// * `title`: The string to sanitize.
/// * `lowercase`: If `true`, the resulting string will be converted to lowercase.
///
/// # Behavior
///
/// The function iterates through each character:
/// * Alphanumeric characters, dashes (`-`), and underscores (`_`) are preserved.
/// * Spaces (` `) are replaced by underscores (`_`).
/// * All other special characters are replaced by dashes (`-`).
///
/// # Returns
///
/// A sanitized string suitable for file system paths.
pub fn sanitize_filename(title: &str, lowercase: bool) -> String {
    let sanitized: String = title
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
            ' ' => '_',
            _ => '-',
        })
        .collect();

    if lowercase {
        sanitized.to_lowercase()
    } else {
        sanitized
    }
}

/// Retrieves or creates a dedicated profile directory for a web application.
///
/// # Parameters
///
/// * `browser_id`: The browser identifier.
/// * `codename`: The sanitized application name.
///
/// # Returns
///
/// The string path to the isolated profile directory.
pub fn get_profile_dir(browser_id: &str, codename: &str) -> Result<String, Box<dyn Error>> {
    let profile_base = dirs::home_dir()
        .ok_or("Could not determine home directory")?
        .join(".local/share/websynap");

    let profile_dir = profile_base.join(format!("{}_profiles/{}", browser_id, codename));
    fs::create_dir_all(&profile_dir)?;

    Ok(profile_dir.to_string_lossy().to_string())
}

/// Opens a URL using the specified browser with the appropriate operational mode.
///
/// This function integrates with the desktop shortcuts system to ensure consistency
/// in commands, flags, and user profiles across the application.
///
/// # Parameters
///
/// * `title`: The title of the link, used to generate a unique profile and window class.
/// * `url`: The web address to be opened.
/// * `browser_id`: The identifier for the browser (e.g., "chrome", "firefox", "brave").
/// * `is_webapp`: If `true`, launch the browser in a standalone window mode.
/// * `custom_command`: An optional path to a specific browser executable.
/// * `custom_based`: The engine ID to use if the `browser_id` is "custom".
///
/// # Behavior
///
/// * **Chromium-based**: If `is_webapp` is true, it uses the `--app` flag, assigns a
///   custom window class/name for window manager identification, and sets a
///   dedicated `--user-data-dir`.
/// * **Firefox-based**: If `is_webapp` is true, it opens a new window with a
///   dedicated profile and the `--no-remote` flag to isolate the instance.
/// * **Validation**: It resolves the browser binary path and profile directory
///   before attempting to spawn the process.
///
/// # Returns
///
/// `Ok(())` if the browser process was successfully spawned, or an `Err` containing
/// the reason for failure (e.g., unknown browser, missing binary, or IO error).
pub fn open_link_with_browser(
    title: &str,
    url: &str,
    browser_id: &str,
    is_webapp: bool,
    custom_command: Option<&str>,
    custom_based: u32,
) -> Result<(), Box<dyn Error>> {
    println!(
        "[DEBUG BROWSER_OPTION] Opening link with browser_id: {}",
        browser_id
    );

    let binary = find_binary(custom_command, browser_id)?;
    let codename = sanitize_filename(title, false);

    if binary.contains("xdg-open") {
        println!("[DEBUG BROWSER_OPTION] Using xdg-open fallback. Ignoring engine flags.");
        Command::new("xdg-open").arg(url).spawn()?;
        return Ok(());
    }

    let engine_based = if browser_id == "custom" {
        custom_based
    } else {
        selected_browser(browser_id)
            .ok_or_else(|| format!("Unknown browser: {}", browser_id))?
            .based
    };

    let profile = get_profile_dir(browser_id, &codename)?;
    let mut cmd = Command::new(&binary);

    match engine_based {
        CHROMIUM_BASED => {
            println!("[DEBUG BROWSER_OPTION] Using Chromium-based flags for binary: {}", binary);

            if is_webapp {
                cmd.arg(format!("--app={}", url))
                    .arg(format!("--class=WebApp-{}", codename))
                    .arg(format!("--name=WebApp-{}", codename))
                    .arg(format!("--user-data-dir={}", profile));
                println!("[DEBUG BROWSER_OPTION] Chromium WebApp mode with --app flag");
            } else {
                cmd.arg(url);
                println!("[DEBUG BROWSER_OPTION] Chromium normal mode");
            }
            cmd.spawn()?;
        }
        FIREFOX_BASED => {
            println!("[DEBUG BROWSER_OPTION] Using Firefox-based flags for binary: {}", binary);

            if is_webapp {
                cmd.arg("--new-window")
                    .arg(url)
                    .arg("--profile")
                    .arg(profile)
                    .arg("--no-remote");
                println!("[DEBUG BROWSER_OPTION] Firefox WebApp mode with --kiosk flag");
            } else {
                cmd.arg("--new-tab").arg(url);
                println!("[DEBUG BROWSER_OPTION] Firefox normal mode");
            }
            cmd.spawn()?;
        }
        _ => {
            return Err(format!("Unsupported browser engine type for: {}", browser_id).into());
        }
    }

    println!("[DEBUG BROWSER_OPTION] Browser process spawned successfully");
    Ok(())
}
