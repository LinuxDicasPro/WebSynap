//! Links panel UI component.
//!
//! This module manages the display of the main link collection, including
//! search/filter results, catalog views, and specialized selection modes
//! for bulk operations.

use crate::icons;
use crate::messages::{ActionButtonType, Message};
use crate::state::{AppState, SelectionModeType};
use crate::styles::{
    COLOR_ACCENT, COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, COLOR_TEXT_TERTIARY, PADDING_LARGE,
    PADDING_MEDIUM, PADDING_SMALL, button_danger, button_invisible, button_primary,
    button_secondary, button_secondary_selected, checkbox_style, container_primary, font_size,
    font_size_medium, font_size_title, tooltip_icon_style, tooltip_style,
};
use crate::view::components::common::make_scrollable_row;
use iced::widget::{Image, button, checkbox, column, container, mouse_area, row, text, tooltip};
use iced::{Alignment, ContentFit, Element, Fill, Padding};

/// Builds the primary links panel display.
///
/// This panel adapts based on the current selection mode (None, Move, or Delete)
/// and displays either the link list or an empty state message.
///
/// # Parameters
///
/// * `state`: Reference to the current application state.
///
/// # Returns
///
/// An `iced::Element` representing the complete links list view.
pub fn build_links_panel(state: &AppState) -> Element<Message> {
    let filtered_links = state.get_filtered_links();
    let catalog_name = state.get_catalog_name(&state.selected_catalog_id);

    // Header section containing title, count, and action controls
    let header = container(
        column![
            row![
                column![
                    text(catalog_name)
                        .size(font_size_title())
                        .color(COLOR_TEXT_PRIMARY),
                    text(format!(
                        "{} {}",
                        filtered_links.len(),
                        if filtered_links.len() == 1 {
                            "link"
                        } else {
                            "links"
                        }
                    ))
                    .size(font_size() - 1.0)
                    .color(COLOR_TEXT_TERTIARY),
                ]
                .spacing(2),
                {
                    // Action controls change significantly during selection mode
                    let element: Element<Message> = if state.selection_mode {
                        let action_button = match state.selection_mode_type {
                            SelectionModeType::Move => {
                                button(text("Move").size(font_size_medium()))
                                    .on_press(Message::ConfirmMove)
                                    .padding([PADDING_SMALL, PADDING_MEDIUM])
                                    .style(button_primary)
                            }
                            SelectionModeType::Delete => {
                                button(text("Remove").size(font_size_medium()))
                                    .on_press(Message::ConfirmDelete)
                                    .padding([PADDING_SMALL, PADDING_MEDIUM])
                                    .style(button_danger)
                            }
                            SelectionModeType::None => button(""),
                        };

                        row![
                            button(
                                text(if state.selected_links.is_empty() {
                                    "Select All"
                                } else {
                                    "Deselect All"
                                })
                                .size(font_size_medium())
                            )
                            .on_press(if state.selected_links.is_empty() {
                                Message::SelectAllLinks
                            } else {
                                Message::DeselectAllLinks
                            })
                            .padding([PADDING_SMALL, PADDING_MEDIUM])
                            .style(button_secondary),
                            text(format!(
                                "{} {}",
                                state.selected_links.len(),
                                if state.selected_links.len() == 1 {
                                    "selected link"
                                } else {
                                    "selected links"
                                }
                            ))
                            .size(font_size_medium())
                            .color(COLOR_TEXT_SECONDARY),
                            container("").width(Fill),
                            action_button,
                            button(icons::x_icon())
                                .on_press(Message::ToggleSelectionMode)
                                .padding(PADDING_SMALL)
                                .style(button_secondary),
                        ]
                        .spacing(PADDING_SMALL)
                        .align_y(Alignment::Center)
                        .into()
                    } else {
                        // Standard mode displays the context menu trigger for selection
                        row![
                            container("").width(Fill),
                            tooltip(
                                row![
                                    button(icons::more_horizontal_icon())
                                        .on_press(Message::ShowMultiSelectionMenu)
                                        .padding(PADDING_SMALL)
                                        .style(button_secondary)
                                ]
                                .padding(Padding {
                                    top: 0.0,
                                    left: 6.0,
                                    bottom: 0.0,
                                    right: 0.0
                                }),
                                "Multi Selection Options",
                                tooltip::Position::Left
                            )
                            .style(tooltip_style)
                        ]
                        .into()
                    };
                    element
                },
            ]
            .spacing(PADDING_LARGE)
            .align_y(Alignment::Center),
        ]
        .spacing(4),
    )
    .padding(PADDING_MEDIUM)
    .width(Fill);

    let mut content = column![header];
    let mut links_list_content = column![].spacing(PADDING_MEDIUM);

    // Empty state view
    if filtered_links.is_empty() {
        links_list_content = links_list_content.push(
            container(
                column![
                    icons::link_icon(),
                    text("No links yet")
                        .size(font_size_medium())
                        .color(COLOR_TEXT_SECONDARY),
                    text("Click \"+ Add\" to create your first link")
                        .size(font_size())
                        .color(COLOR_TEXT_TERTIARY),
                ]
                .spacing(PADDING_MEDIUM)
                .align_x(Alignment::Center),
            )
            .padding(PADDING_LARGE * 2.0)
            .width(Fill)
            .center_x(Fill),
        );
    } else {
        // Iterate and build individual link item widgets
        for (index, link) in filtered_links.iter().enumerate() {
            let real_index = state.links.iter().position(|l| {
                l.url == link.url && l.title == link.title && l.catalog_id == link.catalog_id
            });

            let Some(target_idx) = real_index else {
                continue;
            };

            let link_title = link.title.clone();
            let link_url = link.url.clone();
            let url_for_open = link_url.clone();
            let is_selected = state.selected_links.contains(&target_idx);
            let is_hovered = state.hovered_link_index == Some(target_idx);
            let is_shortcut = link.is_shortcut;
            let is_favorite = link.is_favorite;
            let is_webapp = link.is_webapp;

            // Fetch and render the link's favicon or a default cloud icon
            let icon_widget: Element<Message> = {
                if let Some(handle) = state.get_link_icon(&link.title) {
                    Image::new(handle.clone())
                        .content_fit(ContentFit::ScaleDown)
                        .width(iced::Length::Fixed(36.0))
                        .height(iced::Length::Fixed(36.0))
                        .into()
                } else {
                    icons::cloud_icon().into()
                }
            };

            let render_action_button =
                |is_active: bool,
                 btn_type: ActionButtonType,
                 msg: Message,
                 tooltip_text: &'static str,
                 icon_fn: fn(bool, bool) -> Element<'static, Message>| {
                    // Check if THIS specific button is hovered within the global state.
                    let is_this_btn_hovered = match state.hovered_action_button {
                        Some((idx, t)) => idx == target_idx && t == btn_type,
                        None => false,
                    };

                    mouse_area(
                        tooltip(
                            button(icon_fn(is_active, is_this_btn_hovered))
                                .on_press(msg)
                                .padding([0.0, PADDING_SMALL / 2.0])
                                .style(button_invisible),
                            text(tooltip_text).size(font_size() - 1.0),
                            tooltip::Position::Bottom,
                        )
                        .style(tooltip_icon_style),
                    )
                    .on_enter(Message::ActionButtonHovered(Some((target_idx, btn_type))))
                    .on_exit(Message::ActionButtonHovered(None))
                };

            let mut actions_row = row![].align_y(Alignment::Center);

            if is_shortcut || (is_hovered && !state.selection_mode) {
                actions_row = actions_row.push(render_action_button(
                    is_shortcut,
                    ActionButtonType::Shortcut,
                    Message::ToggleShortcut(target_idx),
                    "Desktop File",
                    icons::bookmark_icon,
                ));
            }

            if is_webapp || (is_hovered && !state.selection_mode) {
                actions_row = actions_row.push(render_action_button(
                    is_webapp,
                    ActionButtonType::WebApp,
                    Message::OpenAsWebapp(target_idx),
                    "WebApp Mode",
                    icons::monitor_icon,
                ));
            }

            if is_favorite || (is_hovered && !state.selection_mode) {
                actions_row = actions_row.push(render_action_button(
                    is_favorite,
                    ActionButtonType::Favorite,
                    Message::ToggleFavorite(target_idx),
                    "Favorite",
                    icons::star_icon,
                ));
            }

            let actions_group = mouse_area(actions_row).on_exit(Message::OnlyButtonHoveredNone);

            let title_row = row![
                text(link_title)
                    .size(font_size_medium())
                    .color(COLOR_TEXT_PRIMARY),
                text("").width(Fill),
                actions_group,
            ]
            .align_y(Alignment::Center)
            .spacing(PADDING_SMALL);

            // Assemble link body based on current interaction mode
            let link_content: Element<Message> = if state.selection_mode {
                row![
                    checkbox(is_selected)
                        .on_toggle(move |_| Message::ToggleLinkSelection(index))
                        .style(checkbox_style),
                    icon_widget,
                    column![
                        title_row,
                        text(link_url).size(font_size()).color(COLOR_ACCENT)
                    ]
                    .spacing(PADDING_SMALL)
                    .width(Fill),
                ]
                .spacing(PADDING_MEDIUM)
                .align_y(Alignment::Center)
                .into()
            } else {
                row![
                    icon_widget,
                    column![
                        title_row,
                        text(link_url).size(font_size()).color(COLOR_ACCENT)
                    ]
                    .spacing(PADDING_SMALL)
                ]
                .spacing(PADDING_MEDIUM)
                .align_y(Alignment::Center)
                .into()
            };

            // Wrap in a button to handle left and right click events
            let link_button: Element<Message> = if state.selection_mode {
                button(container(link_content).width(Fill))
                    .on_press(Message::ToggleLinkSelection(target_idx))
                    .width(Fill)
                    .padding(PADDING_MEDIUM)
                    .style(move |theme, status| {
                        if is_selected {
                            button_secondary_selected(theme, status)
                        } else {
                            button_secondary(theme, status)
                        }
                    })
                    .into()
            } else {
                mouse_area(
                    button(container(link_content).width(Fill))
                        .on_press(Message::OpenLink(url_for_open))
                        .width(Fill)
                        .padding(PADDING_MEDIUM)
                        .style(button_secondary),
                )
                .on_right_press(Message::ShowLinkContextMenu(target_idx))
                .on_enter(Message::LinkHovered(Some(target_idx)))
                .on_exit(Message::LinkHovered(None))
                .into()
            };

            links_list_content = links_list_content.push(link_button);
        }
    }

    // Wrap the link collection in a scrollable container for navigation
    content = content.push(make_scrollable_row(links_list_content, PADDING_MEDIUM));

    container(content.spacing(0).padding(1))
        .width(Fill)
        .height(Fill)
        .style(container_primary)
        .into()
}
