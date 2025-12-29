//! Defines the data structures used by the application state (`AppState`) and configuration (`Config`).
//!
//! These structures form the core domain model of WebSynap, handling the organization
//! of web resources into distinct categories.

use uuid::Uuid;

/// Represents a catalog or collection used for organizing web links.
///
/// A catalog acts as a folder-like container. Each catalog is identified by a
/// unique UUID to ensure consistency even if the display name is changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Catalog {
    /// Unique identifier for the catalog (UUID).
    pub id: String,
    /// User-visible name of the catalog.
    pub name: String,
}

impl Catalog {
    /// Creates a new catalog with a generated unique ID.
    ///
    /// # Parameters
    ///
    /// * `name`: The display name for the new catalog.
    ///
    /// # Returns
    ///
    /// A new [`Catalog`] instance with a fresh UUID.
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
        }
    }

    /// Creates a catalog with a specific ID.
    ///
    /// This is primarily used when deserializing data from the configuration file
    /// to maintain relationship integrity.
    ///
    /// # Parameters
    ///
    /// * `id`: The existing unique identifier.
    /// * `name`: The display name for the catalog.
    ///
    /// # Returns
    ///
    /// A [`Catalog`] instance mapped to the provided ID.
    pub fn with_id(id: String, name: String) -> Self {
        Self { id, name }
    }
}

/// Represents a single saved web application or resource.
///
/// This structure holds the metadata required to launch a web resource,
/// determine its visual icon, and track its integration with the desktop environment.
#[derive(Debug, Clone)]
pub struct Link {
    /// The user-defined title for the link (e.g., "GitHub").
    pub title: String,
    /// The full web address (e.g., "https://github.com").
    pub url: String,
    /// The ID of the catalog this link belongs to, referencing [`Catalog::id`].
    pub catalog_id: String,
    /// Indicates if a local `.desktop` file has been generated for this link.
    pub is_shortcut: bool,
    /// Whether to attempt fetching high-quality logos from Wikimedia Commons.
    pub use_wikimedia: bool,
    /// Indicates if the link is marked as a favorite for quick access.
    pub is_favorite: bool,
    /// Determines if the link should be treated and displayed as a WebApp.
    pub is_webapp: bool,
}

impl Link {
    /// Creates a new `Link` instance with default settings.
    ///
    /// # Parameters
    ///
    /// * `title`: The display name of the link.
    /// * `url`: The destination URL.
    /// * `catalog_id`: The ID of the parent catalog.
    ///
    /// # Returns
    ///
    /// A new [`Link`] instance with `is_shortcut` and `use_wikimedia` set to `false`.
    pub fn new(title: String, url: String, catalog_id: String) -> Self {
        Self {
            title,
            url,
            catalog_id,
            is_shortcut: false,
            use_wikimedia: false,
            is_favorite: false,
            is_webapp: false,
        }
    }

    /// Creates a new `Link` instance with explicit status flags.
    ///
    /// Usually used when loading existing data from storage.
    ///
    /// # Parameters
    ///
    /// * `title`: The display name.
    /// * `url`: The destination URL.
    /// * `catalog_id`: The ID of the parent catalog.
    /// * `is_shortcut`: The current desktop shortcut status.
    /// * `use_wikimedia`: The preference for icon sourcing.
    ///
    /// # Returns
    ///
    /// A fully configured [`Link`] instance.
    pub fn with_shortcut(
        title: String,
        url: String,
        catalog_id: String,
        is_shortcut: bool,
        use_wikimedia: bool,
        is_favorite: bool,
        is_webapp: bool,
    ) -> Self {
        Self {
            title,
            url,
            catalog_id,
            is_shortcut,
            use_wikimedia,
            is_favorite,
            is_webapp,
        }
    }
}
