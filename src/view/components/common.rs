//! Common UI components and layout utilities.
//!
//! This module provides shared data structures for dropdown selections and
//! core layout functions for managing modas, backdrops, and positioning
//! context menus within the application.

use crate::context_menu_position::{MenuDimensions, calculate_menu_position};
use crate::messages::Message;
use crate::styles::backdrop_style;
use crate::view::components::modals::default_scrollable;
use iced::widget::{Column, Stack, container, mouse_area, row};
use iced::{Element, Fill, Padding, Size};
use std::fmt;

/// Represents a selection option for a Catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogOption {
    /// The unique identifier for the catalog.
    pub id: String,
    /// The human-readable name of the catalog.
    pub name: String,
}

impl fmt::Display for CatalogOption {
    /// Formats the CatalogOption to display its name.
    ///
    /// # Returns
    ///
    /// A `fmt::Result` indicating the success of the write operation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Represents a selection option for a resource's opening mode (e.g., normal or webapp).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenModeOption {
    /// The unique identifier for the open mode.
    pub id: String,
    /// The human-readable name of the open mode.
    pub name: String,
}

impl fmt::Display for OpenModeOption {
    /// Formats the OpenModeOption to display its name.
    ///
    /// # Returns
    ///
    /// A `fmt::Result` indicating the success of the write operation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Creates a full-screen, transparent backdrop element.
///
/// This is typically used beneath a modal or dropdown to intercept clicks,
/// allowing the UI element to be dismissed when the user clicks outside.
///
/// # Parameters
///
/// * `ignore_click`: If `true`, clicking the backdrop sends a generic update message;
///   otherwise, it sends a message to close active menus.
///
/// # Returns
///
/// An `iced::Element` covering the entire screen to handle background interaction.
pub fn backdrop<'a>(ignore_click: bool) -> Element<'a, Message> {
    mouse_area(container("").width(Fill).height(Fill).style(backdrop_style))
        .on_press(if ignore_click {
            Message::UpdateWindow
        } else {
            Message::CloseMenus
        })
        .into()
}

/// Conditionally pushes a modal window onto the UI stack.
///
/// This function handles the logic for displaying center-aligned blocking modas
/// and their associated backdrops.
///
/// # Parameters
///
/// * `stack`: The current UI `Stack`.
/// * `condition`: If `true`, the modal is added to the stack; otherwise, it is skipped.
/// * `modal`: A closure that returns the modal `Element` to be displayed.
///
/// # Returns
///
/// The updated `Stack<'a, Message>` containing the backdrop and modal if the condition was met.
pub fn push_if<'a>(
    stack: Stack<'a, Message>,
    condition: bool,
    modal: impl Fn() -> Element<'a, Message>,
) -> Stack<'a, Message> {
    if condition {
        stack.push(backdrop(true)).push(centered_modal(modal()))
    } else {
        stack
    }
}

/// Conditionally pushes a context menu onto the UI stack at a specific calculated position.
///
/// This function manages non-blocking menus (like right-click menus) and ensures they
/// stay within the window boundaries.
///
/// # Parameters
///
/// * `stack`: The current UI `Stack`.
/// * `condition`: If `true`, the context menu is rendered; otherwise, it is skipped.
/// * `cursor_pos`: The `(x, y)` coordinates of the mouse cursor.
/// * `menu_dimensions`: The expected width and height of the menu.
/// * `window_size`: The current size of the application window.
/// * `menu`: A closure that returns the menu `Element` to be displayed.
///
/// # Returns
///
/// The updated `Stack<'a, Message>` containing the menu and a dismissible backdrop if active.
pub fn push_context_menu<'a>(
    mut stack: Stack<'a, Message>,
    condition: bool,
    cursor_pos: (f32, f32),
    menu_dimensions: MenuDimensions,
    window_size: Size,
    menu: impl FnOnce() -> Element<'a, Message>,
) -> Stack<'a, Message> {
    if condition {
        // Calculate the necessary padding to position the menu based on the cursor and screen edges
        let (top, right, bottom, left) =
            calculate_menu_position(cursor_pos, menu_dimensions, window_size);

        stack = stack
            .push(backdrop(false))
            .push(container(menu()).padding(Padding {
                top,
                right,
                bottom,
                left,
            }));
    }
    stack
}

/// Wraps a `Column` of content inside a standardized, vertically scrollable row.
///
/// Used primarily for the main content area where links or lists are displayed.
///
/// # Parameters
///
/// * `content`: The `Column` containing elements to be placed inside the scrollable area.
/// * `inner_padding`: Padding applied inside the scrollable container.
///
/// # Returns
///
/// An `iced::Element` containing the scrollable widget wrapped in a row.
pub fn make_scrollable_row(content: Column<Message>, inner_padding: f32) -> Element<Message> {
    // Apply consistent inner padding to the column content
    let wrapped = content.padding(Padding {
        top: 0.0,
        right: inner_padding,
        bottom: inner_padding,
        left: inner_padding,
    });

    let scroll = default_scrollable(wrapped);

    row![scroll]
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 6.0,
            left: 0.0,
        })
        .into()
}

/// Centers an element on the screen using a fulfilled container with center alignment.
///
/// Typically used for modal dialogs and confirmation boxes.
///
/// # Parameters
///
/// * `modal`: The `Element` that needs to be centered.
///
/// # Returns
///
/// An `iced::Element` configured as a centered container wrapping the provided modal.
pub fn centered_modal(modal: Element<Message>) -> Element<Message> {
    container(modal)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .into()
}
