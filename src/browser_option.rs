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
/// Constant representing a Falkon-based browser engine.
pub const FALKON_BASED: u32 = 3;
/// Constant representing an Epiphany-based browser engine.
pub const EPIPHANY_BASED: u32 = 4;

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
    EngineOption {
        id: FALKON_BASED,
        name: "Falkon Based",
    },
    EngineOption {
        id: EPIPHANY_BASED,
        name: "Epiphany Based",
    },
];

/// Defines the supported external browser options, including their IDs, display names,
/// and common command line paths used for discovery.
pub const BROWSER_OPTIONS: &[BrowserOption] = &[
    BrowserOption {
        id: "chrome",
        based: CHROMIUM_BASED,
        name: "Chrome",
        cmds: &["/usr/bin/google-chrome-stable", "/usr/bin/google-chrome"],
        fallback: "google-chrome-stable",
    },
    BrowserOption {
        id: "chrome-beta",
        based: CHROMIUM_BASED,
        name: "Chrome (Beta)",
        cmds: &["/usr/bin/google-chrome-beta"],
        fallback: "google-chrome-beta",
    },
    BrowserOption {
        id: "chromium",
        based: CHROMIUM_BASED,
        name: "Chromium",
        cmds: &["/usr/bin/chromium", "/usr/bin/chromium-browser"],
        fallback: "chromium-browser",
    },
    BrowserOption {
        id: "chromium-bin",
        based: CHROMIUM_BASED,
        name: "Chromium (Bin)",
        cmds: &["/usr/bin/chromium-bin-browser"],
        fallback: "chromium-bin-browser",
    },
    BrowserOption {
        id: "firefox",
        based: FIREFOX_BASED,
        name: "Firefox",
        cmds: &["/usr/bin/firefox"],
        fallback: "firefox",
    },
    BrowserOption {
        id: "firefox-dev",
        based: FIREFOX_BASED,
        name: "Firefox Developer Edition",
        cmds: &["/usr/bin/firefox-developer-edition"],
        fallback: "firefox-developer-edition",
    },
    BrowserOption {
        id: "firefox-nightly",
        based: FIREFOX_BASED,
        name: "Firefox Nightly",
        cmds: &["/usr/bin/firefox-nightly"],
        fallback: "firefox-nightly",
    },
    BrowserOption {
        id: "firefox-esr",
        based: FIREFOX_BASED,
        name: "Firefox Extended Support Release",
        cmds: &["/usr/bin/firefox-esr"],
        fallback: "firefox-esr",
    },
    BrowserOption {
        id: "brave",
        based: CHROMIUM_BASED,
        name: "Brave Browser",
        cmds: &["/usr/bin/brave-browser", "/usr/bin/brave"],
        fallback: "brave-browser",
    },
    BrowserOption {
        id: "brave-bin",
        based: CHROMIUM_BASED,
        name: "Brave (Bin)",
        cmds: &["/usr/bin/brave-bin"],
        fallback: "brave-bin",
    },
    BrowserOption {
        id: "falkon",
        based: FALKON_BASED,
        name: "Falkon",
        cmds: &["/usr/bin/falkon"],
        fallback: "falkon",
    },
    BrowserOption {
        id: "epiphany",
        based: EPIPHANY_BASED,
        name: "Epiphany",
        cmds: &["/usr/bin/epiphany"],
        fallback: "epiphany",
    },
    BrowserOption {
        id: "ungoogled-chromium",
        based: CHROMIUM_BASED,
        name: "Ungoogled Chromium",
        cmds: &["/usr/bin/ungoogled-chromium"],
        fallback: "ungoogled-chromium",
    },
    BrowserOption {
        id: "floorp",
        based: FIREFOX_BASED,
        name: "Floorp",
        cmds: &["/usr/bin/floorp"],
        fallback: "floorp",
    },
    BrowserOption {
        id: "librewolf",
        based: FIREFOX_BASED,
        name: "LibreWolf",
        cmds: &["/usr/bin/librewolf"],
        fallback: "librewolf",
    },
    BrowserOption {
        id: "waterfox",
        based: FIREFOX_BASED,
        name: "Waterfox",
        cmds: &["/usr/bin/waterfox"],
        fallback: "waterfox",
    },
    BrowserOption {
        id: "waterfox-current",
        based: FIREFOX_BASED,
        name: "Waterfox Current",
        cmds: &["/usr/bin/waterfox-current"],
        fallback: "waterfox-current",
    },
    BrowserOption {
        id: "waterfox-classic",
        based: FIREFOX_BASED,
        name: "Waterfox Classic",
        cmds: &["/usr/bin/waterfox-classic"],
        fallback: "waterfox-classic",
    },
    BrowserOption {
        id: "waterfox-g3",
        based: FIREFOX_BASED,
        name: "Waterfox 3rd Generation",
        cmds: &["/usr/bin/waterfox-g3"],
        fallback: "waterfox-g3",
    },
    BrowserOption {
        id: "waterfox-g4",
        based: FIREFOX_BASED,
        name: "Waterfox 4rd Generation",
        cmds: &["/usr/bin/waterfox-g4"],
        fallback: "waterfox-g4",
    },
    BrowserOption {
        id: "flashpeak-slimjet",
        based: CHROMIUM_BASED,
        name: "FlashPeak Slimjet",
        cmds: &["/usr/bin/flashpeak-slimjet"],
        fallback: "flashpeak-slimjet",
    },

    // Browser(BROWSER_TYPE_CHROMIUM, "Thorium", "thorium-browser", "/usr/bin/thorium-browser"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Naver Whale", "naver-whale-stable", "/usr/bin/naver-whale-stable"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Yandex", "yandex-browser", "/usr/bin/yandex-browser"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Vivaldi", "vivaldi-stable", "/usr/bin/vivaldi-stable"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Vivaldi Snapshot", "vivaldi-snapshot", "/usr/bin/vivaldi-snapshot"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Microsoft Edge", "microsoft-edge-stable", "/usr/bin/microsoft-edge-stable"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Microsoft Edge Beta", "microsoft-edge-beta", "/usr/bin/microsoft-edge-beta"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Microsoft Edge Dev", "microsoft-edge-dev", "/usr/bin/microsoft-edge-dev"),

    // Browser(BROWSER_TYPE_FIREFOX_SNAP, "Firefox (Snap)", "/snap/bin/firefox", "/snap/bin/firefox"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Chromium (Snap)", "chromium", "/snap/bin/chromium"),

    // Browser(BROWSER_TYPE_FLOORP_FLATPAK, "Floorp (Flatpak)", "/var/lib/flatpak/exports/bin/one.ablaze.floorp", "/var/lib/flatpak/exports/bin/one.ablaze.floorp"),
    // Browser(BROWSER_TYPE_FLOORP_FLATPAK, "Floorp (Flatpak)", ".local/share/flatpak/exports/bin/one.ablaze.floorp", ".local/share/flatpak/exports/bin/one.ablaze.floorp")
    // Browser(BROWSER_TYPE_CHROMIUM, "Yandex (Flatpak)", "/var/lib/flatpak/exports/bin/ru.yandex.Browser", "/var/lib/flatpak/exports/bin/ru.yandex.Browser"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Yandex (Flatpak)", ".local/share/flatpak/exports/bin/ru.yandex.Browser", ".local/share/flatpak/exports/bin/ru.yandex.Browser"),
    // Browser(BROWSER_TYPE_FALKON, "Falkon (Flatpak)", "/var/lib/flatpak/exports/bin/org.kde.falkon", "/var/lib/flatpak/exports/bin/org.kde.falkon"),
    // Browser(BROWSER_TYPE_FALKON, "Falkon (Flatpak)", ".local/share/flatpak/exports/bin/org.kde.falkon", ".local/share/flatpak/exports/bin/org.kde.falkon"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Edge (Flatpak)", "/var/lib/flatpak/exports/bin/com.microsoft.Edge", "/var/lib/flatpak/exports/bin/com.microsoft.Edge"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Edge (Flatpak)", ".local/share/flatpak/exports/bin/com.microsoft.Edge", ".local/share/flatpak/exports/bin/com.microsoft.Edge"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Brave (Flatpak)", "/var/lib/flatpak/exports/bin/com.brave.Browser", "/var/lib/flatpak/exports/bin/com.brave.Browser"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Brave (Flatpak)", ".local/share/flatpak/exports/bin/com.brave.Browser", ".local/share/flatpak/exports/bin/com.brave.Browser"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Ungoogled Chromium (Flatpak)", "/var/lib/flatpak/exports/bin/io.github.ungoogled_software.ungoogled_chromium", "/var/lib/flatpak/exports/bin/io.github.ungoogled_software.ungoogled_chromium"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Ungoogled Chromium (Flatpak)", ".local/share/flatpak/exports/bin/io.github.ungoogled_software.ungoogled_chromium", ".local/share/flatpak/exports/bin/io.github.ungoogled_software.ungoogled_chromium"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Chromium (Flatpak)", "/var/lib/flatpak/exports/bin/org.chromium.Chromium", "/var/lib/flatpak/exports/bin/org.chromium.Chromium"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Chromium (Flatpak)", ".local/share/flatpak/exports/bin/org.chromium.Chromium", ".local/share/flatpak/exports/bin/org.chromium.Chromium"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Vivaldi (Flatpak)", "/var/lib/flatpak/exports/bin/com.vivaldi.Vivaldi", "/var/lib/flatpak/exports/bin/com.vivaldi.Vivaldi"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Vivaldi (Flatpak)", ".local/share/flatpak/exports/bin/com.vivaldi.Vivaldi", ".local/share/flatpak/exports/bin/com.vivaldi.Vivaldi"),
    // Browser(BROWSER_TYPE_WATERFOX_FLATPAK, "Waterfox (Flatpak)", "/var/lib/flatpak/exports/bin/net.waterfox.waterfox", "/var/lib/flatpak/exports/bin/net.waterfox.waterfox"),
    // Browser(BROWSER_TYPE_WATERFOX_FLATPAK, "Waterfox (Flatpak)", ".local/share/flatpak/exports/bin/net.waterfox.waterfox", ".local/share/flatpak/exports/bin/net.waterfox.waterfox"),
    // Browser(BROWSER_TYPE_LIBREWOLF_FLATPAK,  "LibreWolf (Flatpak)", "/var/lib/flatpak/exports/bin/io.gitlab.librewolf-community", "/var/lib/flatpak/exports/bin/io.gitlab.librewolf-community"),
    // Browser(BROWSER_TYPE_LIBREWOLF_FLATPAK,  "LibreWolf (Flatpak)", ".local/share/flatpak/exports/bin/io.gitlab.librewolf-community", ".local/share/flatpak/exports/bin/io.gitlab.librewolf-community"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Chrome (Flatpak)", "/var/lib/flatpak/exports/bin/com.google.Chrome", "/var/lib/flatpak/exports/bin/com.google.Chrome"),
    // Browser(BROWSER_TYPE_CHROMIUM, "Chrome (Flatpak)", ".local/share/flatpak/exports/bin/com.google.Chrome", ".local/share/flatpak/exports/bin/com.google.Chrome"),
    // Browser(BROWSER_TYPE_FIREFOX_FLATPAK, "Firefox (Flatpak)", "/var/lib/flatpak/exports/bin/org.mozilla.firefox", "/var/lib/flatpak/exports/bin/org.mozilla.firefox"),
    // Browser(BROWSER_TYPE_FIREFOX_FLATPAK, "Firefox (Flatpak)", ".local/share/flatpak/exports/bin/org.mozilla.firefox", ".local/share/flatpak/exports/bin/org.mozilla.firefox"),
    // Browser(BROWSER_TYPE_ZEN_FLATPAK, "Zen (Flatpak)", "/var/lib/flatpak/exports/bin/app.zen_browser.zen", "/var/lib/flatpak/exports/bin/app.zen_browser.zen"),
    // Browser(BROWSER_TYPE_ZEN_FLATPAK, "Zen (Flatpak)", ".local/share/flatpak/exports/bin/app.zen_browser.zen", ".local/share/flatpak/exports/bin/app.zen_browser.zen"),

    BrowserOption {
        id: "custom",
        based: UNKNOWN_BASED,
        name: "Other",
        cmds: &[],
        fallback: "xdg-open",
    },
];

/// Represents a configuration for a supported web browser.
#[derive(Default, Debug, Clone, Eq)]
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

impl BrowserOption {
    /// Checks if the browser is installed by verifying the existence of its associated binaries.
    ///
    /// # Returns
    ///
    /// Returns `true` if at least one of the absolute paths defined in `self.cmds` exists on the disk.
    pub fn is_installed(&self) -> bool {
        self.cmds
            .iter()
            .any(|path| Path::new(path).exists())
    }
}

impl PartialEq for BrowserOption {
    /// Compares two browser options for equality based on their unique identifier.
    ///
    /// # Parameters
    ///
    /// * `other`: The other `BrowserOption` to compare against.
    ///
    /// # Returns
    ///
    /// Returns `true` if both options share the same `id`.
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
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
            println!("[DEBUG BROWSER_OPTION] Using Chromium-based flags");

            if is_webapp {
                cmd.arg(format!("--app={}", url))
                    .arg(format!("--class=websynap-{}", codename))
                    .arg(format!("--name=websynap-{}", codename))
                    .arg(format!("--user-data-dir={}", profile))
                    .arg("--no-default-browser-check")
                    .arg("--no-first-run");
                println!("[DEBUG BROWSER_OPTION] Chromium WebApp mode with --app flag");
            } else {
                cmd.arg(url);
                println!("[DEBUG BROWSER_OPTION] Chromium normal mode");
            }
            cmd.spawn()?;
        }
        FIREFOX_BASED => {
            println!("[DEBUG BROWSER_OPTION] Using Firefox-based flags");
            cmd.arg("--new-tab").arg(url);

            if is_webapp {
                cmd.arg("--profile")
                    .arg(profile)
                    .arg("--no-remote");
                println!("[DEBUG BROWSER_OPTION] Firefox WebApp mode");
            }

            cmd.spawn()?;
        }
        FALKON_BASED => {
            println!("[DEBUG BROWSER_OPTION] Using Falkon-based flags");
            cmd.arg(url);

            if is_webapp {
                cmd.arg(format!("--wmclass=websynap-{}", codename))
                    .arg(format!("--profile={}", profile))
                    .arg("--no-remote");
            }

            cmd.spawn()?;
        }

        EPIPHANY_BASED => {
            println!("[DEBUG BROWSER_OPTION] Using Epiphany-based flags");
            cmd.arg(url);

            if is_webapp {
                cmd.arg("--application-mode")
                    .arg(format!("--profile={}", profile));
            }

            cmd.spawn()?;
        }
        _ => {
            eprintln!("Unsupported browser engine type for: {}", browser_id);
            cmd.arg(url);
            cmd.spawn()?;
        }
    }

    println!("[DEBUG BROWSER_OPTION] Browser process spawned successfully");
    Ok(())
}
