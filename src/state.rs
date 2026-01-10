//! The `state` module defines the central structure (`AppState`) that holds all
//! application data and temporary UI state. It includes methods for initialization,
//! data retrieval, filtering, and persisting data to the configuration.

use crate::browser_option::sanitize_filename;
use crate::config::Config;
use crate::config_models::{Catalog, Link};
use crate::icon_downloader::get_thumb_cache_dir;
use crate::messages::ActionButtonType;
use crate::view::components::modals::SettingsTab;
use iced::widget::image::Handle;
use iced::{Point, Size};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Constant ID used for the virtual catalog containing **all** links.
pub const ALL_CATALOG_ID: &str = "all";
/// Constant ID used for the virtual catalog containing links with no assigned category.
pub const UNCATEGORIZED_ID: &str = "uncategorized";
/// Constant ID used for the virtual catalog containing only favorite links.
pub const FAVORITES_ID: &str = "favorites";

/// Defines the operational mode for the UI selection overlay.
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionModeType {
    /// No selection mode active.
    None,
    /// Mode for moving multiple links to a different catalog.
    Move,
    /// Mode for deleting multiple links simultaneously.
    Delete,
}

/// The central structure holding the entire application's runtime state.
///
/// `AppState` acts as the "Model" in the MVU (Model-View-Update) architecture,
/// containing everything from persisted user data to transient UI flags like modal visibility.
pub struct AppState {
    /// List of user-defined catalogs (categories).
    pub catalogs: Vec<Catalog>,
    /// List of all stored links.
    pub links: Vec<Link>,
    /// ID of the currently selected catalog for display in the UI.
    pub selected_catalog_id: String,

    /// Flag to control the visibility of the multi-selection action menu.
    pub show_multi_selection_menu: bool,
    /// Flag to control the visibility of the delete selected links confirmation modal.
    pub show_delete_selected_modal: bool,
    /// Current selection mode type: None, Move, or Delete.
    pub selection_mode_type: SelectionModeType,

    /// Flag to control the visibility of the main "Add" menu dropdown.
    pub show_add_menu: bool,
    /// Flag to control the visibility of the "Add Catalog" modal.
    pub show_add_catalog_modal: bool,
    /// Flag to control the visibility of the "Add Link" modal.
    pub show_add_link_modal: bool,
    /// Flag to control the visibility of the "Rename Catalog" modal.
    pub show_rename_catalog_modal: bool,
    /// Flag to control the visibility of the "Delete Catalog" modal.
    pub show_delete_catalog_modal: bool,
    /// Flag to control the visibility of the "Edit Link" modal.
    pub show_edit_link_modal: bool,
    /// Flag to control the visibility of the "Delete Link" modal.
    pub show_delete_link_modal: bool,
    /// Flag to control the visibility of the "Settings" modal.
    pub show_settings_modal: bool,
    /// Flag to control the visibility of the "Move Links" modal.
    pub show_move_links_modal: bool,

    /// Flag and ID for the context menu on catalogs.
    pub show_catalog_context_menu: bool,
    pub context_menu_catalog_id: String,
    pub context_menu_position: (f32, f32),

    /// Flag and index for the context menu on links.
    pub show_link_context_menu: bool,
    pub context_menu_link_index: usize,

    /// Current cursor position in the application window.
    pub cursor_position: Option<Point>,

    /// Global multi-selection toggle for links.
    pub selection_mode: bool,
    /// Indices of the links currently selected in the UI.
    pub selected_links: HashSet<usize>,
    /// Destination catalog ID for a bulk "Move" operation.
    pub move_links_catalog_id: String,

    /// Temporary input for the name of a new catalog.
    pub new_catalog_name: String,
    /// Temporary input for the title of a new link.
    pub new_link_title: String,
    /// Temporary input for the URL of a new link.
    pub new_link_url: String,
    /// Temporary selected catalog ID when adding a new link.
    pub new_link_catalog_id: String,
    /// Whether to use Wikimedia for icon download when creating a new link.
    pub new_link_use_wikimedia: bool,

    /// ID of the catalog currently being renamed.
    pub rename_catalog_id: String,
    /// Temporary input for the new name of the catalog being renamed.
    pub rename_catalog_name: String,

    /// ID of the catalog currently pending deletion.
    pub delete_catalog_id: String,

    /// Index of the link currently being edited.
    pub edit_link_index: usize,
    /// Temporary input for the edited link title.
    pub edit_link_title: String,
    /// Temporary input for the edited link URL.
    pub edit_link_url: String,
    /// Temporary selected catalog ID for the edited link.
    pub edit_link_catalog_id: String,
    /// Whether to use Wikimedia for icon download when editing a link.
    pub edit_link_use_wikimedia: bool,
    /// Original value of `use_wikimedia` to detect changes during editing.
    pub edit_link_original_use_wikimedia: bool,

    /// Index of the link currently pending deletion.
    pub delete_link_index: usize,

    /// User's preferred browser (e.g., "chrome" or "firefox").
    pub default_browser: String,
    /// User's preferred open mode (e.g., "normal" or "webapp").
    pub default_open_mode: String,

    /// Sync manager responsible for rclone operations.
    pub sync_manager: Arc<crate::sync_manager::SyncManager>,
    /// Configured rclone remote name.
    pub remote_name: String,
    /// Whether sync is triggered manually or automatically.
    pub manual_sync: bool,
    /// List of available rclone remotes detected on the system.
    pub available_remotes: Vec<String>,
    /// Last result of a rclone status check.
    pub rclone_status: Option<Result<(), String>>,

    /// In-memory cache of link icons indexed by link title.
    pub link_icons_cache: HashMap<String, Handle>,
    /// The current size of the application window.
    pub window_size: Size,
    /// Flag to control the visibility of the cloud recovery/restoration modal.
    pub show_recovery_modal: bool,
    /// Stores the index of the link row currently under the mouse cursor.
    pub hovered_link_index: Option<usize>,
    /// Tracks the specific link index and action type currently focused by the mouse.
    pub hovered_action_button: Option<(usize, ActionButtonType)>,
    /// Currently active tab in the settings modal.
    pub active_tab: SettingsTab,
    /// The numeric identifier representing the engine base for custom browsers.
    pub custom_browser_base: u32,
    /// The user-defined absolute path to a specific browser executable binary.
    pub custom_browser_path: String,
}

impl AppState {
    /// Initializes a new `AppState` by loading data and settings from the configuration file.
    ///
    /// # Behavior
    ///
    /// * Call `Config::load()` to read data from disk.
    /// * User-defined catalogs are loaded and sorted **alphabetically**.
    /// * The initially selected catalog is set to **`ALL_CATALOG_ID`**.
    /// * Icons are preloaded from the thumbnail cache directory into `link_icons_cache`.
    /// * All UI modal flags are initialized to `false`.
    ///
    /// # Returns
    ///
    /// A new, fully initialized `AppState` instance.
    pub fn new() -> Self {
        let config = Config::load();
        let mut catalogs = config.to_catalogs();

        catalogs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        let links = config.to_links();

        let mut link_icons_cache = HashMap::new();
        if let Ok(cache_dir) = get_thumb_cache_dir() {
            for link in &links {
                let icon_path =
                    cache_dir.join(format!("{}.png", sanitize_filename(&link.title, true)));
                if icon_path.exists() {
                    if let Ok(bytes) = std::fs::read(&icon_path) {
                        link_icons_cache.insert(link.title.clone(), Handle::from_bytes(bytes));
                    }
                }
            }
        }

        Self {
            catalogs,
            links,
            selected_catalog_id: ALL_CATALOG_ID.to_string(),
            show_multi_selection_menu: false,
            show_delete_selected_modal: false,
            selection_mode_type: SelectionModeType::None,
            show_add_menu: false,
            show_add_catalog_modal: false,
            show_add_link_modal: false,
            show_rename_catalog_modal: false,
            show_delete_catalog_modal: false,
            show_edit_link_modal: false,
            show_delete_link_modal: false,
            show_settings_modal: false,
            show_move_links_modal: false,
            show_catalog_context_menu: false,
            context_menu_catalog_id: String::new(),
            context_menu_position: (0.0, 0.0),
            show_link_context_menu: false,
            context_menu_link_index: 0,
            cursor_position: None,
            selection_mode: false,
            selected_links: HashSet::new(),
            move_links_catalog_id: String::new(),
            new_catalog_name: String::new(),
            new_link_title: String::new(),
            new_link_url: String::new(),
            new_link_catalog_id: ALL_CATALOG_ID.to_string(),
            new_link_use_wikimedia: false,
            rename_catalog_id: String::new(),
            rename_catalog_name: String::new(),
            delete_catalog_id: String::new(),
            edit_link_index: 0,
            edit_link_title: String::new(),
            edit_link_url: String::new(),
            edit_link_catalog_id: String::new(),
            edit_link_use_wikimedia: false,
            edit_link_original_use_wikimedia: false,
            delete_link_index: 0,
            default_browser: config.settings.default_browser,
            default_open_mode: config.settings.default_open_mode,
            sync_manager: Arc::new(crate::sync_manager::SyncManager::new()),
            remote_name: config.settings.remote_name,
            manual_sync: config.settings.manual_sync,
            available_remotes: Vec::new(),
            rclone_status: None,
            window_size: Size::new(850.0, 450.0),
            link_icons_cache,
            show_recovery_modal: false,
            hovered_link_index: None,
            hovered_action_button: None,
            active_tab: SettingsTab::General,
            custom_browser_base: config.settings.custom_browser_base,
            custom_browser_path: config.settings.custom_browser_path,
        }
    }

    /// Checks if there are any uncategorized links.
    ///
    /// # Behavior
    ///
    /// A link is considered uncategorized if its `catalog_id` matches `UNCATEGORIZED_ID`
    /// or if it points to a catalog ID that does not exist in the current `catalogs` list.
    ///
    /// # Returns
    ///
    /// `true` if at least one link is missing a valid category; `false` otherwise.
    pub fn has_uncategorized_links(&self) -> bool {
        self.links.iter().any(|link| {
            link.catalog_id == UNCATEGORIZED_ID
                || !self.catalogs.iter().any(|c| c.id == link.catalog_id)
        })
    }

    /// Returns all catalogs in the desired display order for the UI sidebar.
    ///
    /// # Behavior
    ///
    /// The order is strictly:
    /// 1. The virtual "**All**" catalog (`ALL_CATALOG_ID`).
    /// 2. User-created catalogs, sorted alphabetically.
    /// 3. The virtual "**Uncategorized**" catalog (`UNCATEGORIZED_ID`) - **only if it contains links**.
    ///
    /// # Returns
    ///
    /// A `Vec<Catalog>` containing the ordered list for sidebar rendering.
    pub fn get_sorted_catalogs(&self) -> Vec<Catalog> {
        let mut result = Vec::new();

        result.push(Catalog::with_id(
            ALL_CATALOG_ID.to_string(),
            "All".to_string(),
        ));

        if self.has_favorite_links() {
            result.push(Catalog::with_id(
                FAVORITES_ID.to_string(),
                "Favorites".to_string(),
            ));
        }

        let mut user_catalogs = self.catalogs.clone();
        user_catalogs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        result.extend(user_catalogs);

        if self.has_uncategorized_links() {
            result.push(Catalog::with_id(
                UNCATEGORIZED_ID.to_string(),
                "Uncategorized".to_string(),
            ));
        }

        result
    }

    /// Checks if there are any links marked as favorites in the application.
    ///
    /// # Behavior
    ///
    /// It iterates through the entire list of links in the current state and
    /// returns true as soon as it encounters a link where the `is_favorite`
    /// property is set to `true`.
    ///
    /// # Returns
    ///
    /// `true` if at least one link is favorited; `false` otherwise.
    pub fn has_favorite_links(&self) -> bool {
        self.links.iter().any(|link| link.is_favorite)
    }

    /// Filters the list of links based on the current `selected_catalog_id`.
    ///
    /// # Behavior
    ///
    /// * **All**: Returns every link in the application.
    /// * **Uncategorized**: Returns links with no valid catalog assignment.
    /// * **Specific Catalog**: Returns only links matching the selected ID.
    ///
    /// In all cases, the resulting list is sorted alphabetically by title.
    ///
    /// # Returns
    ///
    /// A `Vec<&Link>` containing references to the filtered and sorted links.
    pub fn get_filtered_links(&self) -> Vec<&Link> {
        let mut filtered: Vec<&Link> = if self.selected_catalog_id == ALL_CATALOG_ID {
            self.links.iter().collect()
        } else if self.selected_catalog_id == FAVORITES_ID {
            self.links.iter().filter(|link| link.is_favorite).collect()
        } else if self.selected_catalog_id == UNCATEGORIZED_ID {
            self.links
                .iter()
                .filter(|link| {
                    link.catalog_id == UNCATEGORIZED_ID
                        || !self.catalogs.iter().any(|c| c.id == link.catalog_id)
                })
                .collect()
        } else {
            self.links
                .iter()
                .filter(|link| link.catalog_id == self.selected_catalog_id)
                .collect()
        };

        filtered.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));

        filtered
    }

    /// Retrieves the display name for a given catalog ID.
    ///
    /// # Parameters
    ///
    /// * `catalog_id`: The ID of the catalog to look up.
    ///
    /// # Returns
    ///
    /// The human-readable name of the catalog. Returns **"Unknown"** if the ID is not found.
    pub fn get_catalog_name(&self, catalog_id: &str) -> String {
        if catalog_id == ALL_CATALOG_ID {
            return "All".to_string();
        }
        if catalog_id == FAVORITES_ID {
            return "Favorites".to_string();
        }
        if catalog_id == UNCATEGORIZED_ID {
            return "Uncategorized".to_string();
        }

        self.catalogs
            .iter()
            .find(|c| c.id == catalog_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Unknown".to_string())
    }

    /// Triggers an automatic cloud synchronization if conditions are met.
    ///
    /// # Behavior
    ///
    /// Sync is only triggered if `manual_sync` is false and a `remote_name` is configured.
    pub fn trigger_auto_sync(&self) {
        if !self.manual_sync && !self.remote_name.is_empty() {
            self.sync_manager.trigger_sync(self.remote_name.clone());
        }
    }

    /// Converts the current `AppState` into a `Config` structure and saves it to disk.
    ///
    /// # Behavior
    ///
    /// This is the primary persistence method. It serializes the state to the configuration file
    /// and triggers a background sync if auto-sync is enabled.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on success, or an error if the save operation fails.
    pub fn save_to_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config = Config::from_state(
            &self.catalogs,
            &self.links,
            &self.default_browser,
            &self.default_open_mode,
            &self.remote_name,
            self.manual_sync,
            &self.custom_browser_path,
            self.custom_browser_base,
        );
        config.save()?;

        self.trigger_auto_sync();

        Ok(())
    }

    /// Retrieves an icon handle from the cache for a specific link.
    ///
    /// # Parameters
    ///
    /// * `link_title`: The title of the link whose icon should be retrieved.
    ///
    /// # Returns
    ///
    /// `Some(Handle)` if the icon is in memory, or `None` if it hasn't been cached.
    pub fn get_link_icon(&self, link_title: &str) -> Option<Handle> {
        self.link_icons_cache.get(link_title).cloned()
    }

    /// Adds or updates an icon in the in-memory cache.
    ///
    /// # Parameters
    ///
    /// * `link_title`: The title of the link the icon belongs to.
    /// * `bytes`: The raw image data (e.g., PNG/JPG).
    pub fn cache_link_icon(&mut self, link_title: String, bytes: Vec<u8>) {
        let handle = Handle::from_bytes(bytes);
        self.link_icons_cache.insert(link_title, handle);
    }

    /// Removes an icon from the cache.
    ///
    /// # Behavior
    ///
    /// This should be called when a link is deleted or renamed to prevent stale entries.
    ///
    /// # Parameters
    ///
    /// * `link_title`: The title of the link to remove from cache.
    pub fn remove_link_icon(&mut self, link_title: &str) {
        self.link_icons_cache.remove(link_title);
    }

    /// Reloads all data from disk into the current runtime state.
    ///
    /// # Behavior
    ///
    /// This method performs a full refresh of catalogs, links, and settings from the local config file.
    /// It is primarily used after synchronization operations (such as Recovery or Pull) where the
    /// disk contents have changed externally. It also clears and repopulates the icon cache.
    pub fn reload_from_disk(&mut self) {
        let config = Config::load();
        let mut catalogs = config.to_catalogs();
        catalogs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        self.catalogs = catalogs;
        self.links = config.to_links();
        self.remote_name = config.settings.remote_name;
        self.manual_sync = config.settings.manual_sync;
        self.default_browser = config.settings.default_browser;
        self.default_open_mode = config.settings.default_open_mode;

        // Clear icon cache to force a reload of updated/new icons
        self.link_icons_cache.clear();

        // Reload icons from the thumb cache directory
        if let Ok(cache_dir) = get_thumb_cache_dir() {
            for link in &self.links {
                let icon_path =
                    cache_dir.join(format!("{}.png", sanitize_filename(&link.title, true)));
                if icon_path.exists() {
                    if let Ok(bytes) = std::fs::read(&icon_path) {
                        self.link_icons_cache
                            .insert(link.title.clone(), Handle::from_bytes(bytes));
                    }
                }
            }
        }
    }
}

impl Default for AppState {
    /// Provides the default constructor, which simply calls [`AppState::new`].
    ///
    /// # Returns
    ///
    /// A new, initialized instance of `AppState`.
    fn default() -> Self {
        Self::new()
    }
}
