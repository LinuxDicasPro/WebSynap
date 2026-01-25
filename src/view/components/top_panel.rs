//! Top panel UI component for the application.
//!
//! This module defines the header bar of WebSynap, which contains the branding,
//! global action buttons (Add), synchronization controls, and settings access.

use crate::icons;
use crate::messages::Message;
use crate::state::AppState;
use crate::styles::{
    COLOR_TEXT_PRIMARY, PADDING_LARGE, PADDING_MEDIUM, PADDING_SMALL, button_primary,
    button_secondary, container_top_panel, font_size_medium, font_size_title, tooltip_style,
};
use iced::widget::{button, container, row, text, tooltip};
use iced::{Alignment, Element, Fill};

/// Creates the application's top navigation panel (header bar).
///
/// This panel includes the application title, an "Add" button, a sync button (conditional),
/// and a "Settings" button.
///
/// # Parameters
///
/// * `state`: Reference to the application state to check sync and configuration status.
///
/// # Returns
///
/// An `iced::Element` representing the complete top panel widget.
pub fn top_panel<'a>(state: &AppState) -> Element<'a, Message> {
    let sync_state = state.sync_manager.get_state();
    let show_sync_button = state.manual_sync || sync_state.is_syncing;
    let sync_button_visible = !state.remote_name.is_empty() && show_sync_button;

    // Build the primary action row (e.g., the Add button)
    let buttons_row = row![
        button(
            row![icons::plus_icon(), text("Add").size(font_size_medium())]
                .spacing(PADDING_SMALL)
                .align_y(Alignment::Center)
        )
        .on_press(Message::AddButtonPressed)
        .padding([PADDING_SMALL, PADDING_MEDIUM])
        .style(button_primary),
    ]
    .spacing(PADDING_SMALL);

    let mut visible_sync = row![];
    let mut sync_tooltip = "Sync";

    if sync_button_visible {
        let sync_btn = if sync_state.is_syncing {
            // Display an active, rotating sync icon without press action while syncing
            sync_tooltip = "Syncing";
            button(icons::sync_icon(sync_state.rotation, true))
                .padding(PADDING_SMALL)
                .style(button_secondary)
        } else {
            // Display a static sync icon that triggers synchronization on press
            sync_tooltip = "Sync";
            button(icons::sync_icon(0.0, false))
                .on_press(Message::TriggerSync)
                .padding(PADDING_SMALL)
                .style(button_secondary)
        };

        visible_sync = visible_sync.push(sync_btn);
    }

    container(
        row![
            text("WebSynap")
                .size(font_size_title())
                .color(COLOR_TEXT_PRIMARY),
            buttons_row,
            // Flexible space to push later buttons to the right side
            container(text("")).width(Fill),
            row![
                tooltip(
                    row![visible_sync].padding([PADDING_MEDIUM / 2.0, 0.0]),
                    sync_tooltip,
                    tooltip::Position::Bottom
                )
                .style(tooltip_style),
                tooltip(
                    row![
                        button(icons::settings_icon())
                            .on_press(Message::ShowSettings)
                            .padding(PADDING_SMALL)
                            .style(button_secondary)
                    ]
                    .padding([PADDING_MEDIUM / 2.0, 0.0]),
                    "Settings",
                    tooltip::Position::Bottom
                )
                .style(tooltip_style),
            ]
            .spacing(PADDING_SMALL),
        ]
        .spacing(PADDING_LARGE + 6.0)
        .padding([PADDING_MEDIUM / 2.0, PADDING_MEDIUM])
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .style(container_top_panel)
    .into()
}
