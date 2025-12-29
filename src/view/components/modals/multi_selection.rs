//! Modal views for bulk link operations.
//!
//! This module provides the user interface for performing actions on multiple
//! selected links, such as moving them to different catalogs or batch deletion.

use crate::messages::Message;
use crate::state::AppState;
use crate::styles::{
    COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, MODAL_SIZE, PADDING_LARGE, PADDING_MEDIUM,
    font_size_medium, font_size_title, modal_style, pick_list_menu, pick_list_style,
};
use crate::view::components::CatalogOption;
use crate::view::components::modals::{
    ButtonStyle, generic_confirm_dialog, modal_button,
};
use iced::widget::{column, container, pick_list, row, text};
use iced::{Element, Fill};

/// Creates the modal window for moving multiple selected links to a new catalog.
///
/// This modal displays the number of links being moved and provides a dropdown
/// to select the destination catalog.
///
/// # Parameters
///
/// * `state`: A reference to the current application state, used to determine
///   the selected links, available catalogs, and the currently selected destination ID.
///
/// # Returns
///
/// An `iced::Element` representing the Move Links modal.
pub fn move_links_modal(state: &AppState) -> Element<Message> {
    // Get the number of currently selected links for the UI display
    let count = state.selected_links.len();

    // Map the application's catalogs into a format compatible with the UI pick list
    let catalog_options: Vec<CatalogOption> = state
        .catalogs
        .iter()
        .map(|catalog| CatalogOption {
            id: catalog.id.clone(),
            name: catalog.name.clone(),
        })
        .collect();

    // Find the currently selected catalog option to display in the dropdown
    let selected_catalog = catalog_options
        .iter()
        .find(|opt| opt.id == state.move_links_catalog_id)
        .cloned();

    // Build the modal content layout
    let modal_content = column![
        text(format!("Move {} link(s)", count))
            .size(font_size_title())
            .color(COLOR_TEXT_PRIMARY),
        text("Select destination category:")
            .size(font_size_medium())
            .color(COLOR_TEXT_SECONDARY),
        pick_list(catalog_options, selected_catalog, |option| {
            Message::MoveLinksCatalogChanged(option.id)
        })
        .placeholder("Choose a category")
        .width(Fill)
        .padding(PADDING_MEDIUM)
        .style(pick_list_style)
        .menu_style(pick_list_menu),
        row![
            modal_button("Cancel", Message::CloseMenus, ButtonStyle::Secondary),
            modal_button("Move", Message::ConfirmMoveLinks, ButtonStyle::Primary),
        ]
        .spacing(PADDING_MEDIUM)
        .width(Fill),
    ]
    .spacing(PADDING_LARGE)
    .padding(PADDING_LARGE);

    container(modal_content)
        .width(MODAL_SIZE)
        .style(modal_style)
        .into()
}

/// Creates the modal window for confirming the deletion of multiple selected links.
///
/// # Parameters
///
/// * `state`: A reference to the current application state, used to count selected links.
///
/// # Returns
///
/// An `iced::Element` representing the Delete Selected Links confirmation modal.
pub fn delete_selected_links_modal(state: &AppState) -> Element<Message> {
    let count = state.selected_links.len();

    // Use the generic confirm dialog component to request user verification
    generic_confirm_dialog(
        "Remove Links",
        format!(
            "Are you sure you want to delete {} {}?",
            count,
            if count == 1 { "link" } else { "links" }
        ),
        Some(String::from("This action cannot be undone.")),
        "Delete",
        "Cancel",
        Message::DeleteSelectedLinks,
        Message::CloseMenus,
    )
    .into()
}
