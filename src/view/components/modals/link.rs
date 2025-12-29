//! Modal views for link management.
//!
//! This module provides the user interface for creating, editing, and deleting
//! individual links. It uses a generalized form structure to ensure
//! consistency between addition and modification workflows.

use crate::messages::Message;
use crate::state::{ALL_CATALOG_ID, AppState, UNCATEGORIZED_ID};
use crate::styles::{
    COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, MODAL_SIZE, PADDING_LARGE, PADDING_MEDIUM,
    PADDING_SMALL, checkbox_style, font_size, font_size_medium, font_size_title, modal_style,
    pick_list_menu, pick_list_style,
};
use crate::view::components::CatalogOption;
use crate::view::components::modals::{
    ButtonStyle, default_scrollable, generic_confirm_dialog, modal_button, modal_text_input,
};
use iced::widget::{checkbox, column, container, pick_list, row, text};
use iced::{Alignment, Element, Fill, Padding};
use uuid::Uuid;

/// Retrieves the list of valid catalogs that a link can be assigned to.
///
/// Filters out system catalogs like 'ALL' and 'UNCATEGORIZED'.
///
/// # Parameters
///
/// * `state`: A reference to the current application state.
///
/// # Returns
///
/// A vector of `CatalogOption` suitable for use in a pick list.
fn get_link_catalog_options(state: &AppState) -> Vec<CatalogOption> {
    let sorted_catalogs = state.get_sorted_catalogs();
    sorted_catalogs
        .iter()
        .filter(|c| c.id != ALL_CATALOG_ID && c.id != UNCATEGORIZED_ID)
        .map(|c| CatalogOption {
            id: c.id.clone(),
            name: c.name.clone(),
        })
        .collect()
}

/// Creates a generalized form modal used for both adding a new link and editing an existing one.
///
/// # Parameters
///
/// * `state`: Current application state.
/// * `title`: The modal title (e.g., "New Link", "Edit Link").
/// * `subtitle`: The modal subtitle/description.
/// * `input_title`: The current value for the title input field.
/// * `input_url`: The current value for the URL input field.
/// * `use_wikimedia`: The current state of the "Use Wikimedia" checkbox.
/// * `selected_catalog_id`: The ID of the currently selected catalog.
/// * `on_title_changed`: The function producing a `Message` when the title input changes.
/// * `on_url_changed`: The function producing a `Message` when the URL input changes.
/// * `on_catalog_changed`: The function producing a `Message` when the catalog selection changes.
/// * `on_wikimedia_changed`: The function producing a `Message` when the checkbox state changes.
/// * `on_submit`: The `Message` sent when the final action button is pressed.
///
/// # Returns
///
/// An `iced::Element` representing the link form modal.
fn link_form_modal<'a>(
    state: &AppState,
    title: &'a str,
    subtitle: &'a str,
    input_title: &'a str,
    input_url: &'a str,
    use_wikimedia: bool,
    selected_catalog_id: Uuid,
    on_title_changed: fn(String) -> Message,
    on_url_changed: fn(String) -> Message,
    on_catalog_changed: fn(String) -> Message,
    on_wikimedia_changed: fn(bool) -> Message,
    on_submit: Message,
) -> Element<'a, Message> {
    // Prepare the list of available categories for the dropdown
    let catalog_options: Vec<CatalogOption> = get_link_catalog_options(state);

    // Identify the currently selected catalog option for the pick_list state
    let selected_catalog = catalog_options
        .iter()
        .find(|opt| opt.id == selected_catalog_id.to_string())
        .cloned();

    // Define the catalog selection dropdown widget
    let catalog_selector = pick_list(
        catalog_options,
        selected_catalog,
        move |option: CatalogOption| on_catalog_changed(option.id.parse().unwrap()),
    )
    .placeholder("Select a catalog")
    .text_size(font_size_medium())
    .padding(PADDING_MEDIUM)
    .style(pick_list_style)
    .menu_style(pick_list_menu)
    .width(Fill);

    // Build the scrollable body of the form containing text inputs and toggles
    let scrollable_content = column![
        modal_text_input(
            "Title",
            "Ex: Google Drive, GitHub, YouTube...",
            input_title,
            on_title_changed,
            Option::from(on_submit.clone()),
            None
        ),
        modal_text_input(
            "URL",
            "https://...",
            input_url,
            on_url_changed,
            Option::from(on_submit.clone()),
            None
        ),
        column![
            text("Catalog")
                .size(font_size())
                .color(COLOR_TEXT_SECONDARY),
            catalog_selector
        ]
        .spacing(PADDING_SMALL),
        row![
            checkbox(use_wikimedia)
                .label("Use Wikimedia for search icon (alternative)")
                .on_toggle(on_wikimedia_changed)
                .style(checkbox_style),
        ]
        .align_y(Alignment::Center)
        .padding(Padding {
            top: PADDING_MEDIUM,
            right: 0.0,
            bottom: 0.0,
            left: 0.0
        }),
    ]
    .spacing(PADDING_MEDIUM)
    .padding(Padding {
        top: 0.0,
        right: PADDING_MEDIUM,
        bottom: PADDING_SMALL,
        left: 0.0,
    });

    // Assemble the full modal structure with header, content, and footer buttons
    let modal_content = column![
        text(title)
            .size(font_size_title())
            .color(COLOR_TEXT_PRIMARY),
        text(subtitle).size(font_size()).color(COLOR_TEXT_SECONDARY),
        default_scrollable(scrollable_content),
        row![
            modal_button("Cancel", Message::CloseMenus, ButtonStyle::Secondary),
            modal_button(title, on_submit, ButtonStyle::Primary),
        ]
        .spacing(PADDING_MEDIUM)
    ]
    .spacing(PADDING_LARGE)
    .padding(PADDING_LARGE);

    container(modal_content)
        .width(MODAL_SIZE)
        .height(MODAL_SIZE - 80.0)
        .style(modal_style)
        .into()
}

/// Creates the modal window for adding a new Link.
///
/// This function calls the generalized `link_form_modal` with arguments specific to link creation.
///
/// # Parameters
///
/// * `state`: Current application state.
///
/// # Returns
///
/// An `iced::Element` representing the New Link modal.
pub fn link_modal(state: &AppState) -> Element<Message> {
    link_form_modal(
        state,
        "New Link",
        "Add a new link to your collection",
        &state.new_link_title,
        &state.new_link_url,
        state.new_link_use_wikimedia,
        state.new_link_catalog_id.parse().unwrap_or_default(),
        Message::NewLinkTitleChanged,
        Message::NewLinkUrlChanged,
        Message::NewLinkCatalogChanged,
        Message::NewLinkUseWikimediaChanged,
        Message::SaveLink,
    )
}

/// Creates the modal window for editing an existing Link.
///
/// This function calls the generalized `link_form_modal` with arguments specific to link editing.
///
/// # Parameters
///
/// * `state`: Current application state.
///
/// # Returns
///
/// An `iced::Element` representing the Edit Link modal.
pub fn edit_link_modal(state: &AppState) -> Element<Message> {
    link_form_modal(
        state,
        "Edit Link",
        "Update your link information",
        &state.edit_link_title,
        &state.edit_link_url,
        state.edit_link_use_wikimedia,
        state.edit_link_catalog_id.parse().unwrap_or_default(),
        Message::EditLinkTitleChanged,
        Message::EditLinkUrlChanged,
        Message::EditLinkCatalogChanged,
        Message::EditLinkUseWikimediaChanged,
        Message::SaveEditedLink,
    )
}

/// Creates the modal window for confirming the deletion of a Link.
///
/// Uses a generic confirmation dialog for consistency.
///
/// # Parameters
///
/// * `state`: Current application state, used to retrieve the title of the link being deleted.
///
/// # Returns
///
/// An `iced::Element` representing the Delete Link confirmation modal.
pub fn delete_link_modal<'a>(state: &AppState) -> Element<'a, Message> {
    // Safely retrieve the title of the link targeted for deletion
    let link_title = if let Some(link) = state.links.get(state.delete_link_index) {
        link.title.clone()
    } else {
        "Unknown".to_string()
    };

    // Trigger the standard confirmation dialog UI
    generic_confirm_dialog(
        "Delete Link",
        format!("Are you sure you want to delete \"{}\"?", link_title,),
        Some(String::from("This action cannot be undone.")),
        "Delete",
        "Cancel",
        Message::ConfirmDeleteLink,
        Message::CloseMenus,
    )
    .into()
}
