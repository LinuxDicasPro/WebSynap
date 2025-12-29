//! Catalog sidebar UI component.
//!
//! This module handles the rendering of the catalog navigation drawer,
//! allowing users to switch between different categories and access
//! management features via context menus.

use crate::messages::Message;
use crate::state::{ALL_CATALOG_ID, AppState, FAVORITES_ID, UNCATEGORIZED_ID};
use crate::styles::{
    COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, COLOR_TEXT_TERTIARY, PADDING_MEDIUM, PADDING_SMALL,
    button_catalog, container_primary, font_size, font_size_medium,
};
use crate::view::components::common::make_scrollable_row;
use iced::widget::{button, column, container, mouse_area, row, text};
use iced::{Alignment, Element, Fill};

/// Builds the catalog list panel, typically displayed on the left sidebar.
///
/// This panel provides the primary navigation for filtering links by catalog.
/// It highlights the active selection and enables right-click context menus
/// for user-created catalogs.
///
/// # Parameters
///
/// * `state`: A reference to the application state used to fetch and sort catalog data.
///
/// # Returns
///
/// An `iced::Element` containing the styled sidebar with the scrollable catalog list.
pub fn build_catalog_list(state: &AppState) -> Element<Message> {
    let sorted_catalogs = state.get_sorted_catalogs();

    // Sidebar Header: Title and total catalog count
    let header = container(
        column![
            text("Catalogs")
                .size(font_size_medium())
                .color(COLOR_TEXT_PRIMARY),
            text(format!(
                "{} {}",
                state.catalogs.len(),
                if state.catalogs.len() == 1 {
                    "catalog"
                } else {
                    "catalogs"
                }
            ))
            .size(font_size() - 1.0)
            .color(COLOR_TEXT_TERTIARY),
        ]
        .spacing(2),
    )
    .padding(PADDING_MEDIUM)
    .width(Fill);

    let mut catalog_list_content = column![].spacing(PADDING_SMALL);

    // Build each catalog entry in the sidebar
    for catalog in sorted_catalogs {
        let is_selected = catalog.id == state.selected_catalog_id;
        let can_edit = catalog.id != ALL_CATALOG_ID
            && catalog.id != FAVORITES_ID
            && catalog.id != UNCATEGORIZED_ID;
        let catalog_id = catalog.id.clone();
        let catalog_name = catalog.name.clone();

        let catalog_row =
            row![
                text(catalog_name.clone())
                    .size(font_size_medium())
                    .color(if is_selected {
                        COLOR_TEXT_PRIMARY
                    } else {
                        COLOR_TEXT_SECONDARY
                    }),
            ]
            .spacing(PADDING_SMALL)
            .align_y(Alignment::Center);

        if can_edit {
            let context_id = catalog_id.clone();
            let select_id = catalog_id.clone();

            // Wrap in the mouse_area to capture right-click for the context menu
            let catalog_button = mouse_area(
                button(catalog_row)
                    .on_press(Message::SelectCatalog(select_id))
                    .width(Fill)
                    .padding(PADDING_MEDIUM)
                    .style(move |theme, status| button_catalog(theme, status, is_selected)),
            )
            .on_right_press(Message::ShowCatalogContextMenu(context_id));

            catalog_list_content = catalog_list_content.push(catalog_button);
        } else {
            // Standard system button without context menu support
            let button_id = catalog_id.clone();
            let catalog_button = button(catalog_row)
                .on_press(Message::SelectCatalog(button_id))
                .width(Fill)
                .padding(PADDING_MEDIUM)
                .style(move |theme, status| button_catalog(theme, status, is_selected));

            catalog_list_content = catalog_list_content.push(catalog_button);
        }
    }

    container(
        column![
            header,
            make_scrollable_row(catalog_list_content, PADDING_SMALL),
        ]
        .spacing(0),
    )
    .padding(1)
    .width(260)
    .height(Fill)
    .style(container_primary)
    .into()
}
