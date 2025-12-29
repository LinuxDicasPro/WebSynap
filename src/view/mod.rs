//! Main view composition module.
//!
//! This module serves as the primary orchestrator for the application's UI. It
//! assembles the layout from various panels (catalogs, links, and top bar) and
//! manages the rendering stack for overlays like context menus and modal dialogs.

mod catalogs_panel;
pub mod components;
mod links_panel;

use crate::context_menu_position;
use crate::messages::Message;
use crate::state::AppState;
use crate::styles::{COLOR_BG_PRIMARY, PADDING_MEDIUM};
use crate::view::components::{ContextMenuType, push_context_menu, push_if};
use catalogs_panel::build_catalog_list;
use iced::widget::{Stack, column, container, row};
use iced::{Element, Fill, Padding};
use links_panel::build_links_panel;

/// The root view function responsible for constructing the entire user interface.
///
/// It uses a layered approach (`iced::widget::Stack`) to handle depth. The bottom
/// layer consists of the main application content, while later layers
/// conditionally render backdrops, context menus, and modal dialogs.
///
/// # Parameters
///
/// * `state`: A reference to the application state used to determine visibility
///   and content of various UI layers.
///
/// # Returns
///
/// An `iced::Element` representing the multi-layered visual tree of the application.
pub fn view(state: &AppState) -> Element<Message> {
    // Build the static parts of the interface
    let catalog_list = build_catalog_list(state);
    let links_panel = build_links_panel(state);

    // Assemble the main background content: [Header] over [Sidebar | Links]
    let main_content = column![
        row![components::top_panel(state)].padding(Padding {
            top: PADDING_MEDIUM,
            right: PADDING_MEDIUM,
            left: PADDING_MEDIUM,
            bottom: 0.0,
        }),
        row![catalog_list, links_panel]
            .spacing(PADDING_MEDIUM)
            .height(Fill)
            .padding(PADDING_MEDIUM)
    ]
    .spacing(0);

    let base_layer = container(main_content)
        .width(Fill)
        .height(Fill)
        .style(|_theme| container::Style {
            background: Some(COLOR_BG_PRIMARY.into()),
            ..Default::default()
        });

    // Initialize the visual stack with the base application layer
    let mut stack = Stack::new().push(base_layer);

    // --- Overlay Layer: "Add" Menu ---
    if state.show_add_menu {
        stack = stack.push(components::backdrop(false)).push(
            container(components::add_menu()).padding({
                let (top, right, bottom, left) = context_menu_position::calculate_menu_position(
                    (139.0, 57.0),
                    ContextMenuType::Add.dimensions(),
                    state.window_size,
                );
                Padding {
                    top,
                    right,
                    bottom,
                    left,
                }
            }),
        );
    }

    // --- Overlay Layer: Multi-Selection Actions ---
    if state.show_multi_selection_menu {
        stack = stack.push(components::backdrop(false)).push(
            container(components::multi_selection_menu()).padding({
                let (top, right, bottom, left) = context_menu_position::calculate_menu_position(
                    (state.window_size.width - 25.0, 129.0),
                    ContextMenuType::MultiSelect.dimensions(),
                    state.window_size,
                );
                Padding {
                    top,
                    right,
                    bottom,
                    left,
                }
            }),
        );
    }

    // --- Overlay Layer: Catalog Context Menu ---
    stack = push_context_menu(
        stack,
        state.show_catalog_context_menu,
        state.context_menu_position,
        ContextMenuType::Catalog.dimensions(),
        state.window_size,
        move || components::catalog_context_menu(&state.context_menu_catalog_id),
    );

    // --- Overlay Layer: Link Context Menu ---
    stack = push_context_menu(
        stack,
        state.show_link_context_menu,
        state.context_menu_position,
        ContextMenuType::Link.dimensions(),
        state.window_size,
        move || components::link_context_menu(state.context_menu_link_index),
    );

    let modal_definitions: Vec<(bool, Box<dyn Fn(&AppState) -> Element<Message>>)> = vec![
        (
            state.show_add_catalog_modal,
            Box::new(|s| components::catalog_modal(s)),
        ),
        (
            state.show_add_link_modal,
            Box::new(|s| components::link_modal(s)),
        ),
        (
            state.show_rename_catalog_modal,
            Box::new(|s| components::rename_catalog_modal(s)),
        ),
        (
            state.show_delete_catalog_modal,
            Box::new(|s| components::delete_catalog_modal(s)),
        ),
        (
            state.show_delete_selected_modal,
            Box::new(|s| components::delete_selected_links_modal(s)),
        ),
        (
            state.show_edit_link_modal,
            Box::new(|s| components::edit_link_modal(s)),
        ),
        (
            state.show_delete_link_modal,
            Box::new(|s| components::delete_link_modal(s)),
        ),
        (
            state.show_move_links_modal,
            Box::new(|s| components::move_links_modal(s)),
        ),
        (
            state.show_settings_modal,
            Box::new(|s| components::settings_modal(s)),
        ),
        (
            state.show_recovery_modal,
            Box::new(|s| components::recovery_modal(s)),
        ),
    ];

    let stack = modal_definitions
        .into_iter()
        .fold(stack, |acc, (show, build_fn)| {
            push_if(acc, show, || build_fn(state))
        });

    stack.into()
}
