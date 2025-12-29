//! Main entry point for the view components of the application.
//!
//! This module aggregates and re-exports all UI widgets, including the top panel,
//! context menus, and modal dialogs, providing a clean interface for the main
//! view rendering logic.

pub mod common;
pub mod menus;
pub mod modals;
pub mod top_panel;

// Re-export shared common components
pub use common::{backdrop, push_context_menu, push_if, CatalogOption, OpenModeOption};

// Re-export context and action menus
pub use menus::{
    ContextMenuType, add_menu, catalog_context_menu, link_context_menu, multi_selection_menu,
};

// Re-export all modal window components
pub use modals::{
    catalog_modal, delete_catalog_modal, delete_link_modal, delete_selected_links_modal,
    edit_link_modal, link_modal, move_links_modal, recovery_modal, rename_catalog_modal,
    settings_modal,
};

// Re-export the application header component
pub use top_panel::top_panel;
