//! Context menu components for the application.
//!
//! This module defines various popup menus triggered by user interactions,
//! such as right-clicking or clicking action buttons. It handles menus for
//! adding content, managing catalogs, links, and bulk operations.

use crate::context_menu_position::MenuDimensions;
use crate::icons;
use crate::icons::NORMAL_SIZE;
use crate::messages::Message;
use crate::styles::{PADDING_MEDIUM, PADDING_SMALL, menu_style};
use crate::view::components::modals::{ButtonStyle, modal_button_with_icon};
use iced::Element;
use iced::widget::{column, container};

/// Defines the fixed width for the context menus.
const MENU_SIZE: f32 = 200.0;

/// Represents the different types of context menus available in the UI.
pub enum ContextMenuType {
    /// Menu for adding new catalogs or links.
    Add,
    /// Context menu for catalog-specific actions (Rename/Delete).
    Catalog,
    /// Context menu for link-specific actions (Edit/Shortcut/Delete).
    Link,
    /// Menu for actions applied to multiple selected items.
    MultiSelect,
}

impl ContextMenuType {
    /// Gets the specific width for each menu type.
    ///
    /// # Returns
    ///
    /// The width in pixels as an `f32`.
    pub fn width(&self) -> f32 {
        match self {
            Self::Add => MENU_SIZE + 20.0,
            Self::Catalog => MENU_SIZE,
            Self::Link => MENU_SIZE,
            Self::MultiSelect => MENU_SIZE + 50.0,
        }
    }

    /// Calculates the dynamic height of the menu based on the number of items it contains.
    ///
    /// The calculation accounts for icon sizes, internal padding, and spacing between buttons.
    ///
    /// # Returns
    ///
    /// The calculated height in pixels as an `f32`.
    pub fn height(&self) -> f32 {
        let items = match self {
            Self::Add => 2,
            Self::Catalog => 2,
            Self::Link => 2,
            Self::MultiSelect => 2,
        };

        (items as f32 * (NORMAL_SIZE + PADDING_MEDIUM * 2.0))
            + ((items - 1) as f32 * PADDING_SMALL)
            + PADDING_SMALL * 2.0
    }

    /// Returns the dimensions (width and height) grouped in a single structure.
    ///
    /// # Returns
    ///
    /// A `MenuDimensions` instance containing the width and height of the menu.
    pub fn dimensions(&self) -> MenuDimensions {
        MenuDimensions::new(self.width(), self.height())
    }
}

/// Creates a menu for adding new items (Catalog or Link).
///
/// This menu typically appears when the user interacts with an "Add" button.
///
/// # Returns
///
/// An `iced::Element` representing the Add menu UI widget.
pub fn add_menu<'a>() -> Element<'a, Message> {
    container(
        column![
            modal_button_with_icon(
                Some(icons::folder_icon()),
                Some("Add Catalog"),
                Message::ShowAddCatalog,
                ButtonStyle::Secondary,
                PADDING_MEDIUM
            ),
            modal_button_with_icon(
                Some(icons::external_link_icon()),
                Some("Add Link"),
                Message::ShowAddLink,
                ButtonStyle::Secondary,
                PADDING_MEDIUM
            )
        ]
        .spacing(PADDING_SMALL)
        .padding(PADDING_SMALL),
    )
    .width(ContextMenuType::Add.width())
    .style(menu_style)
    .into()
}

/// Creates a context menu specifically for a Catalog item.
///
/// This menu provides options like Rename and Delete for the specified catalog.
///
/// # Parameters
///
/// * `catalog_id`: The ID of the catalog that this context menu applies to.
///
/// # Returns
///
/// An `iced::Element` representing the Catalog context menu UI widget.
pub fn catalog_context_menu<'a>(catalog_id: &str) -> Element<'a, Message> {
    let rename_id = catalog_id.to_string();
    let delete_id = catalog_id.to_string();

    container(
        column![
            modal_button_with_icon(
                Some(icons::edit_icon()),
                Some("Rename"),
                Message::ShowRenameCatalog(rename_id),
                ButtonStyle::Secondary,
                PADDING_MEDIUM
            ),
            modal_button_with_icon(
                Some(icons::trash_icon()),
                Some("Delete"),
                Message::ShowDeleteCatalog(delete_id),
                ButtonStyle::Danger,
                PADDING_MEDIUM
            ),
        ]
        .spacing(PADDING_SMALL)
        .padding(PADDING_SMALL),
    )
    .width(ContextMenuType::Catalog.width())
    .style(menu_style)
    .into()
}

/// Creates a context menu specifically for a Link item.
///
/// This menu provides options like Edit, Toggle Shortcut, and Delete for the link at the given index.
///
/// # Parameters
///
/// * `state`: The application state to check if the shortcut already exists.
/// * `link_index`: The index of the link that this context menu applies to.
///
/// # Returns
///
/// An `iced::Element` representing the Link context menu UI widget.
pub fn link_context_menu<'a>(link_index: usize) -> Element<'a, Message> {
    container(
        column![
            modal_button_with_icon(
                Some(icons::edit_icon()),
                Some("Edit"),
                Message::ShowEditLink(link_index),
                ButtonStyle::Secondary,
                PADDING_MEDIUM
            ),
            modal_button_with_icon(
                Some(icons::trash_icon()),
                Some("Delete"),
                Message::ShowDeleteLink(link_index),
                ButtonStyle::Danger,
                PADDING_MEDIUM
            ),
        ]
        .spacing(PADDING_SMALL)
        .padding(PADDING_SMALL),
    )
    .width(ContextMenuType::Link.width())
    .style(menu_style)
    .into()
}

/// Creates a context menu for multi-selection actions.
///
/// This menu provides options for moving or deleting multiple selected links.
///
/// # Returns
///
/// An `iced::Element` representing the multi-selection action menu UI widget.
pub fn multi_selection_menu<'a>() -> Element<'a, Message> {
    container(
        column![
            modal_button_with_icon(
                Some(icons::folder_icon()),
                Some("Move to Another Category"),
                Message::ActivateMoveMode,
                ButtonStyle::Secondary,
                PADDING_MEDIUM
            ),
            modal_button_with_icon(
                Some(icons::trash_icon()),
                Some("Remove Links"),
                Message::ActivateDeleteMode,
                ButtonStyle::Danger,
                PADDING_MEDIUM
            ),
        ]
        .spacing(PADDING_SMALL)
        .padding(PADDING_SMALL),
    )
    .width(ContextMenuType::MultiSelect.width())
    .style(menu_style)
    .into()
}
