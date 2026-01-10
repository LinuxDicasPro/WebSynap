//! Configuration management for the WebSynap application.
//!
//! This module handles the serialization, deserialization, loading, and saving
//! of Collections (Catalogs and Links) into a dedicated TOML file, while keeping
//! general settings (default_browser, rclone config, etc.) in a separate
//! configuration file for better organization and reliability.

use crate::browser_option::CHROMIUM_BASED;
use crate::config_models::{Catalog, Link};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// The filename for the general application settings file.
const CONFIG_FILE: &str = "websynap_settings.toml";
/// The filename for the Collections data (Catalogs and Links).
const COLLECTION_FILE: &str = "websynap_collection.toml";

/// The central structure representing the *complete* storable state of the application.
///
/// This structure acts as a container combining the [`CollectionConfig`]
/// and the [`SettingsConfig`], providing a unified interface for state conversion.
#[derive(Debug)]
pub struct Config {
    /// Contains the serializable state of catalogs and links.
    pub collection: CollectionConfig,
    /// Contains the serializable state of user preferences and system settings.
    pub settings: SettingsConfig,
}

/// Contains the general settings that will be saved to `websynap_settings.toml`.
#[derive(Debug, Serialize, Deserialize)]
pub struct SettingsConfig {
    /// The unique identifier of the user's preferred browser.
    pub default_browser: String,
    /// The preference for how links should be opened (e.g., "normal" or "webapp").
    pub default_open_mode: String,
    /// The remote destination name configured in Rclone.
    pub remote_name: String,
    /// Whether the user prefers to trigger cloud synchronization manually.
    pub manual_sync: bool,
    /// An optional user-defined absolute path to a browser executable binary.
    pub custom_browser_path: String,
    /// The numeric identifier representing the engine base for custom browsers.
    pub custom_browser_base: u32,
}

/// Contains the collections data that will be saved to `websynap_collection.toml`.
#[derive(Debug, Serialize, Deserialize)]
pub struct CollectionConfig {
    /// List of storable catalog configurations.
    pub catalogs: Vec<CatalogConfig>,
    /// List of storable link configurations.
    pub links: Vec<LinkConfig>,
}

/// A simplified, serializable representation of a [`Catalog`] for storage.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogConfig {
    /// Unique identifier for the catalog.
    pub id: String,
    /// The human-readable name of the catalog.
    pub name: String,
}

/// A simplified, serializable representation of a [`Link`] for storage.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LinkConfig {
    /// Display title for the link.
    pub title: String,
    /// Destination URL.
    pub url: String,
    /// Reference to the parent catalog ID.
    pub catalog_id: String,
    /// Whether the link is pinned to the desktop/system menu.
    #[serde(default)]
    pub is_shortcut: bool,
    /// Whether to prioritize Wikimedia/Wikipedia for icon fetching.
    #[serde(default)]
    pub use_wikimedia: bool,
    /// Flag indicating if this link should be prioritized in the favorite list.
    #[serde(default)]
    pub is_favorite: bool,
    /// Flag indicating if this link is configured to launch as a standalone web application.
    #[serde(default)]
    pub is_webapp: bool,
}

impl Default for SettingsConfig {
    /// Provides default preferences for fresh application installs.
    fn default() -> Self {
        Self {
            default_browser: "chrome".to_string(),
            default_open_mode: "normal".to_string(),
            remote_name: String::new(),
            manual_sync: false,
            custom_browser_path: String::new(),
            custom_browser_base: CHROMIUM_BASED,
        }
    }
}

impl Default for CollectionConfig {
    /// Provides an empty collection state.
    fn default() -> Self {
        Self {
            catalogs: vec![],
            links: vec![],
        }
    }
}

impl Config {
    /// Creates a new instance of the `Config` structure with empty data and default values.
    ///
    /// # Returns
    ///
    /// A new [`Config`] instance initialized with default settings and an empty collection.
    pub fn new() -> Self {
        Self {
            collection: CollectionConfig::default(),
            settings: SettingsConfig::default(),
        }
    }

    /// Determines the platform-specific base directory for configuration files.
    ///
    /// It attempts to use `XDG_CONFIG_HOME` on Linux or the standard system
    /// configuration path on other platforms.
    ///
    /// # Returns
    ///
    /// A [`PathBuf`] pointing to the application's configuration directory.
    pub fn get_base_config_dir() -> PathBuf {
        let base_config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::config_dir());

        let config_dir = base_config_dir.unwrap().join("websynap");
        fs::create_dir_all(&config_dir).ok();
        config_dir
    }

    /// Returns the full path to the settings file.
    ///
    /// # Returns
    ///
    /// A [`PathBuf`] pointing to `websynap_settings.toml`.
    fn get_settings_path() -> PathBuf {
        Self::get_base_config_dir().join(CONFIG_FILE)
    }

    /// Returns the full path to the collection file.
    ///
    /// # Returns
    ///
    /// A [`PathBuf`] pointing to `websynap_collection.toml`.
    fn get_collection_path() -> PathBuf {
        Self::get_base_config_dir().join(COLLECTION_FILE)
    }

    /// Attempts to load a serializable type from a specific file path.
    ///
    /// If the file is not found, it creates the file with default values
    /// for the generic type `T`.
    ///
    /// # Parameters
    ///
    /// * `path`: The path to the file on disk.
    ///
    /// # Returns
    ///
    /// Returns the deserialized data on success, or a boxed error if
    /// reading/parsing fails.
    fn load_from_file<T>(path: &Path) -> Result<T, Box<dyn Error>>
    where
        T: for<'de> Deserialize<'de> + Default + Serialize,
    {
        match fs::read_to_string(path) {
            Ok(contents) => Ok(toml::from_str(&contents)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let default_config = T::default();
                Self::save_to_file(&default_config, path).ok();
                Ok(default_config)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Saves a serializable type to a specific file path in TOML format.
    ///
    /// # Parameters
    ///
    /// * `data`: The data structure to serialize.
    /// * `path`: The target destination on disk.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on success, or a boxed error on failure.
    fn save_to_file<T>(data: &T, path: &Path) -> Result<(), Box<dyn Error>>
    where
        T: Serialize,
    {
        let toml_string = toml::to_string_pretty(data)?;
        fs::write(path, toml_string)?;
        Ok(())
    }

    /// Loads the settings and collection data from their respective files.
    ///
    /// If parsing fails for either file, a default configuration is returned
    /// for that specific component to avoid application crashes.
    ///
    /// # Returns
    ///
    /// A [`Config`] instance containing both loaded settings and collection data.
    pub fn load() -> Self {
        let settings_path = Self::get_settings_path();
        let collection_path = Self::get_collection_path();

        println!("[DEBUG CONFIG] Loading settings config: {}", settings_path.display());
        println!("[DEBUG CONFIG] Loading collection config: {}", collection_path.display());

        let settings = match Self::load_from_file(&settings_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!(
                    "Error parsing settings config at {}: {e}",
                    settings_path.display()
                );
                SettingsConfig::default()
            }
        };

        let collection = match Self::load_from_file(&collection_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!(
                    "[WARNING CONFIG] Error parsing collection config at {}: {e}",
                    collection_path.display(),
                );
                CollectionConfig::default()
            }
        };

        Self {
            collection,
            settings,
        }
    }

    /// Saves the current configuration state to both settings and collection TOML files.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if both files are written successfully, or a boxed error
    /// if any operation fails.
    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        Self::save_to_file(&self.settings, &Self::get_settings_path())?;
        Self::save_to_file(&self.collection, &Self::get_collection_path())?;
        Ok(())
    }

    /// Converts runtime application state into storable configuration models.
    ///
    /// # Parameters
    ///
    /// * `catalogs`: Slice of runtime [`Catalog`] models.
    /// * `links`: Slice of runtime [`Link`] models.
    /// * `default_browser`: Selected browser ID string.
    /// * `default_open_mode`: Selected open mode string.
    /// * `remote_name`: Target rclone remote name.
    /// * `manual_sync`: Boolean indicating manual sync preference.
    ///
    /// # Returns
    ///
    /// A [`Config`] instance ready for disk persistence.
    pub fn from_state(
        catalogs: &[Catalog],
        links: &[Link],
        default_browser: &str,
        default_open_mode: &str,
        remote_name: &str,
        manual_sync: bool,
        custom_browser_path: &str,
        custom_browser_base: u32,
    ) -> Self {
        let collection = CollectionConfig {
            catalogs: catalogs
                .iter()
                .map(|cat| CatalogConfig {
                    id: cat.id.clone(),
                    name: cat.name.clone(),
                })
                .collect(),
            links: links
                .iter()
                .map(|link| LinkConfig {
                    title: link.title.clone(),
                    url: link.url.clone(),
                    catalog_id: link.catalog_id.clone(),
                    is_shortcut: link.is_shortcut,
                    use_wikimedia: link.use_wikimedia,
                    is_favorite: link.is_favorite,
                    is_webapp: link.is_webapp,
                })
                .collect(),
        };

        let settings = SettingsConfig {
            default_browser: default_browser.to_string(),
            default_open_mode: default_open_mode.to_string(),
            remote_name: remote_name.to_string(),
            manual_sync,
            custom_browser_path: custom_browser_path.to_string(),
            custom_browser_base,
        };

        Self {
            collection,
            settings,
        }
    }

    /// Converts storable catalog data back into application logic models.
    ///
    /// # Returns
    ///
    /// A `Vec<Catalog>` containing the restored runtime objects.
    pub fn to_catalogs(&self) -> Vec<Catalog> {
        self.collection
            .catalogs
            .iter()
            .map(|cat_config| Catalog::with_id(cat_config.id.clone(), cat_config.name.clone()))
            .collect()
    }

    /// Converts storable link data back into application logic models.
    ///
    /// # Returns
    ///
    /// A `Vec<Link>` containing the restored runtime objects.
    pub fn to_links(&self) -> Vec<Link> {
        self.collection
            .links
            .iter()
            .map(|link_config| {
                Link::with_shortcut(
                    link_config.title.clone(),
                    link_config.url.clone(),
                    link_config.catalog_id.clone(),
                    link_config.is_shortcut,
                    link_config.use_wikimedia,
                    link_config.is_favorite,
                    link_config.is_webapp,
                )
            })
            .collect()
    }
}

impl Default for Config {
    /// Provides the default instance of the [`Config`] structure.
    ///
    /// # Returns
    ///
    /// A [`Config`] instance with default settings and empty collections.
    fn default() -> Self {
        Self::new()
    }
}
