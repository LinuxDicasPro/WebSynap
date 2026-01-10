//! The central module for all modal view components in the application.
//!
//! This module organizes and re-exports various modal interfaces used for
//! managing catalogs, links, settings, and multi-selection operations,
//! providing a unified API for the view layer.

mod catalog;
mod components;
mod link;
mod multi_selection;
mod recovery;
pub mod settings;

// Re-export catalog management modals
pub use catalog::{catalog_modal, delete_catalog_modal, rename_catalog_modal};

// Re-export shared modal components and styles
pub use components::{
    ButtonStyle, SettingsTab, default_scrollable, generic_confirm_dialog, modal_button,
    modal_button_with_icon, modal_pick_list, modal_text_input, tab_button,
};

// Re-export individual link management modals
pub use link::{delete_link_modal, edit_link_modal, link_modal};

// Re-export batch operation modals for multiple links
pub use multi_selection::{delete_selected_links_modal, move_links_modal};

// Re-export the main application settings modal
pub use settings::settings_modal;

// Re-export recovery modal
pub use recovery::recovery_modal;
