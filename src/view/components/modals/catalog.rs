//! Modal views for catalog management.
//!
//! This module provides the user interface for creating, renaming, and deleting
//! catalogs. It uses a generalized text input modal to maintain consistency
//! across different catalog-related actions.

use crate::messages::Message;
use crate::state::AppState;
use crate::styles::{
    COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, MODAL_SIZE, PADDING_LARGE, PADDING_MEDIUM, font_size,
    font_size_title, modal_style,
};
use crate::view::components::modals::{
    ButtonStyle, generic_confirm_dialog, modal_button, modal_text_input,
};
use iced::Element;
use iced::widget::{column, container, row, text};

/// Creates a generalized modal window for text input operations related to catalogs (Create or Rename).
///
/// This function abstracts the common structure of a modal with a title, subtitle,
/// a single text input field, and two action buttons.
///
/// # Parameters
///
/// * `title`: The modal's main title (e.g., "New Catalog", "Rename Catalog").
/// * `subtitle`: The modal's description or instruction.
/// * `label`: The label for the text input field.
/// * `placeholder`: The placeholder text for the input field.
/// * `value`: The current value displayed in the text input field.
/// * `on_input`: The function producing a `Message` when the input value changes.
/// * `on_submit`: The `Message` sent when the user presses Enter the input or clicks the primary action button.
/// * `confirm_label`: The text for the primary action button (e.g., "Create Catalog", "Rename").
///
/// # Returns
///
/// An `iced::Element` representing the text input modal.
fn catalog_text_modal<'a>(
    title: &'a str,
    subtitle: &'a str,
    label: &'a str,
    placeholder: &str,
    value: &'a str,
    on_input: fn(String) -> Message,
    on_submit: Message,
    confirm_label: &'a str,
) -> Element<'a, Message> {
    container(
        column![
            text(title)
                .size(font_size_title())
                .color(COLOR_TEXT_PRIMARY),
            text(subtitle).size(font_size()).color(COLOR_TEXT_SECONDARY),
            modal_text_input(
                label,
                placeholder,
                value,
                on_input,
                Option::from(on_submit.clone()),
                None
            ),
            row![
                modal_button("Cancel", Message::CloseMenus, ButtonStyle::Secondary),
                modal_button(confirm_label, on_submit, ButtonStyle::Primary,),
            ]
            .spacing(PADDING_MEDIUM)
        ]
        .spacing(PADDING_LARGE)
        .padding(PADDING_LARGE),
    )
    .width(MODAL_SIZE)
    .style(modal_style)
    .into()
}

/// Creates the modal window for adding a new Catalog.
///
/// This modal takes input for the new catalog's name and provides Save and Cancel buttons.
///
/// # Parameters
///
/// * `state`: A reference to the current application state, used to access `new_catalog_name`.
///
/// # Returns
///
/// An `iced::Element` representing the New Catalog modal.
pub fn catalog_modal(state: &AppState) -> Element<Message> {
    catalog_text_modal(
        "New Catalog",
        "Create a new catalog to organize your links",
        "Catalog name",
        "Ex: Work, Studies, Projects...",
        &state.new_catalog_name,
        Message::NewCatalogNameChanged,
        Message::SaveCatalog,
        "Create Catalog",
    )
}

/// Creates the modal window for renaming an existing Catalog.
///
/// This modal takes input for the new name and provides Save and Cancel buttons.
///
/// # Parameters
///
/// * `state`: A reference to the current application state, used to access `rename_catalog_name`.
///
/// # Returns
///
/// An `iced::Element` representing the Rename Catalog modal.
pub fn rename_catalog_modal(state: &AppState) -> Element<Message> {
    catalog_text_modal(
        "Rename Catalog",
        "Enter a new name for this catalog",
        "New catalog name",
        "Ex: Work, Studies, Projects...",
        &state.rename_catalog_name,
        Message::RenameCatalogNameChanged,
        Message::SaveRenamedCatalog,
        "Rename",
    )
}

/// Creates the modal window for confirming the deletion of a Catalog.
///
/// This modal displays a confirmation message and provides Delete (danger) and Cancel buttons.
///
/// # Parameters
///
/// * `state`: A reference to the current application state, used to retrieve the catalog name and ID.
///
/// # Returns
///
/// An `iced::Element` representing the Delete Catalog confirmation modal.
pub fn delete_catalog_modal<'a>(state: &AppState) -> Element<'a, Message> {
    // Retrieve the current name of the catalog targeted for deletion
    let catalog_name = state.get_catalog_name(&state.delete_catalog_id);

    // Trigger a generic confirmation dialog with detailed warning about link relocation
    generic_confirm_dialog(
        "Delete Catalog",
        format!("Are you sure you want to delete \"{}\"?", catalog_name),
        Some(String::from(
            "All links in this catalog will be moved to Uncategorized.",
        )),
        "Delete",
        "Cancel",
        Message::ConfirmDeleteCatalog,
        Message::CloseMenus,
    )
    .into()
}
