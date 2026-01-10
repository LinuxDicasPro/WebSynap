//! Defines the `Message` enum, which is the communication backbone of the application.
//!
//! Every user interaction (button click, text input, menu selection) or side effect (data loading, saving)
//! produces a variant of this enum, which is then handled by the `update` function in a
//! Model-View-Update (MVU) architecture.

use iced::{Event, Size, keyboard};

/// Represents the different types of interactive buttons available for a link item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActionButtonType {
    /// Action to create or manage a local desktop shortcut.
    Shortcut,
    /// Action to open the link as a standalone web application.
    WebApp,
    /// Action to mark or unmark the link as a favorite.
    Favorite,
}

/// Represents the available tabs within the Settings modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    /// General application settings like browser and open mode.
    General,
    /// Rclone cloud synchronization settings.
    Cloud,
}

/// Represents all possible events and actions within the WebSynap application.
#[derive(Debug, Clone)]
pub enum Message {
    /// Triggered when the main "Add" button in the top panel is pressed.
    AddButtonPressed,
    /// Requests to close any currently open floating menus (Add Menu, Context Menus) or modals.
    CloseMenus,
    /// Shows the settings configuration modal.
    ShowSettings,
    /// Shows the multi-selection action menu for bulk operations.
    ShowMultiSelectionMenu,
    /// Activates selection mode specifically for moving links between catalogs.
    ActivateMoveMode,
    /// Activates selection mode specifically for deleting multiple links.
    ActivateDeleteMode,
    /// Shows the confirmation modal for moving selected links.
    ConfirmMove,
    /// Shows the confirmation modal for deleting selected links.
    ConfirmDelete,
    /// Selects a catalog from the list by its ID, filtering the displayed links.
    SelectCatalog(String),
    /// Displays a context menu at the catalog's location.
    ShowCatalogContextMenu(String),
    /// Displays a context menu at the link's location.
    ShowLinkContextMenu(usize),
    /// Requests to show the "Add New Catalog" modal.
    ShowAddCatalog,
    /// Requests to show the "Add New Link" modal.
    ShowAddLink,
    /// Requests to show the "Rename Catalog" modal for a specific catalog.
    ShowRenameCatalog(String),
    /// Requests to show the "Delete Catalog" confirmation modal.
    ShowDeleteCatalog(String),
    /// Requests to show the "Edit Link" modal for a specific link.
    ShowEditLink(usize),
    /// Requests to show the "Delete Link" confirmation modal.
    ShowDeleteLink(usize),
    /// Updates the state with the latest content of the new catalog name input field.
    NewCatalogNameChanged(String),
    /// Triggered when the user submits the form to save a new catalog.
    SaveCatalog,
    /// Updates the state with the latest content of the new link title input field.
    NewLinkTitleChanged(String),
    /// Updates the state with the latest content of the new link URL input field.
    NewLinkUrlChanged(String),
    /// Updates the state with the selected catalog ID for the new link.
    NewLinkCatalogChanged(String),
    /// Triggered when the user submits the form to save a new link.
    SaveLink,
    /// Updates the state with the new name for the catalog being renamed.
    RenameCatalogNameChanged(String),
    /// Triggered when the user submits the form to save the renamed catalog.
    SaveRenamedCatalog,
    /// Confirms and executes the deletion of a catalog.
    ConfirmDeleteCatalog,
    /// Updates the state with the edited link title.
    EditLinkTitleChanged(String),
    /// Updates the state with the edited link URL.
    EditLinkUrlChanged(String),
    /// Updates the state with the edited link catalog ID.
    EditLinkCatalogChanged(String),
    /// Triggered when the user submits the form to save the edited link.
    SaveEditedLink,
    /// Confirms and executes the deletion of a link.
    ConfirmDeleteLink,
    /// Toggles the application's link selection mode (on/off).
    ToggleSelectionMode,
    /// Toggles the selection status of a single link.
    ToggleLinkSelection(usize),
    /// Selects all links currently visible in the active filter.
    SelectAllLinks,
    /// Deselects all currently selected links.
    DeselectAllLinks,
    /// Updates the destination catalog ID for the multi-link move operation.
    MoveLinksCatalogChanged(String),
    /// Confirms and executes the movement of all selected links to a new catalog.
    ConfirmMoveLinks,
    /// Confirms and executes the deletion of all selected links.
    DeleteSelectedLinks,
    /// Changes the default browser setting in the configuration.
    DefaultBrowserChanged(String),
    /// Changes the default open mode (e.g., normal window or standalone webapp).
    DefaultOpenModeChanged(String),
    /// Changes a custom browser command setting.
    CustomCommandChanged(String, String),
    /// Generic Iced event occurred (used for mouse tracking and window state).
    EventOccurred(Event),
    /// Opens a link in the external browser using the configured settings.
    OpenLink(String),
    /// Captures system keyboard events.
    KeyboardEvent(keyboard::Event),
    /// Internal signal used to trigger a window state refresh.
    UpdateWindow,
    /// Toggles the Linux desktop shortcut (.desktop file) for a link.
    ToggleShortcut(usize),
    /// Toggles whether to search Wikimedia for high-quality icons when adding a link.
    NewLinkUseWikimediaChanged(bool),
    /// Toggles whether to search Wikimedia for high-quality icons when editing a link.
    EditLinkUseWikimediaChanged(bool),
    /// Triggers a manual synchronization via rclone.
    TriggerSync,
    /// Updates the frame of the sync rotation animation.
    UpdateSyncRotation,
    /// Changes the rclone remote name setting.
    RemoteNameChanged(String),
    /// Toggles between automatic and manual sync modes.
    ManualSyncChanged(bool),
    /// Initiates a check for the rclone installation and configuration.
    CheckRcloneStatus,
    /// Updates the application with the result of the rclone status check.
    RcloneStatusChecked(Result<Vec<String>, String>),
    /// Loads a link icon from raw bytes and adds it to the application's runtime cache.
    LoadLinkIcon(String, Vec<u8>),
    /// Updates the application state with the new window dimensions.
    WindowResized(Size),
    /// Checks the recovery status on startup
    CheckRecoveryStatus,
    /// Triggers a manual recovery/pull operation
    TriggerRecovery,
    /// Called when recovery finishes
    RecoveryFinished,
    /// Updates UI after recovery status check
    RecoveryStatusChecked(bool),
    /// Backup completed, start the actual recovery pull
    BackupCompleted(Result<std::path::PathBuf, String>),
    /// Triggered when the mouse enters a link item area
    LinkHovered(Option<usize>),
    /// Toggles the favorite (star) status for a specific link
    ToggleFavorite(usize),
    /// Launches a link in a dedicated browser window without UI decorations
    OpenAsWebapp(usize),
    /// Tracks which specific action icon (shortcut, webapp, favorite) is under the mouse
    ActionButtonHovered(Option<(usize, ActionButtonType)>),
    /// Resets the action button hover state to None when the mouse leaves the icon group
    OnlyButtonHoveredNone,
    /// Triggers a change in the active settings tab.
    TabChanged(SettingsTab),
}
