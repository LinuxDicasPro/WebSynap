//! Shared components for modal windows.
//!
//! This module provides reusable UI elements specifically designed for modal
//! interfaces, including specialized buttons, styled text inputs, and
//! standardized scrollable containers to ensure visual consistency.

use crate::styles::{
    COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, COLOR_TEXT_TERTIARY, MODAL_SIZE, PADDING_LARGE,
    PADDING_MEDIUM, PADDING_SMALL, button_danger, button_primary, button_secondary, font_size,
    font_size_medium, font_size_title, modal_style, scrollbar_style, text_input_style,
};
use iced::widget::scrollable::Direction;
use iced::widget::{Column, Row, button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Element, Fill};

/// Defines the available styles for a modal button.
pub enum ButtonStyle {
    /// Primary action button (e.g., Save, Confirm).
    Primary,
    /// Secondary action button (e.g., Cancel, Back).
    Secondary,
    /// Destructive action button (e.g., Delete, Remove).
    Danger,
}

/// Creates a standardized, vertical scrollable container.
///
/// This function applies a default style, scrollbar configuration, and ensures
/// the container fills the available height.
///
/// # Type Parameters
///
/// * `T`: The message type handled by the application (must be `'a` lifetime compatible).
///
/// # Parameters
///
/// * `content`: The `iced::widget::Column` containing the elements that need to be scrolled.
///
/// # Returns
///
/// An `iced::Element` that wraps the content in a scrollable view.
pub fn default_scrollable<'a, T: 'a>(content: Column<'a, T>) -> Element<'a, T> {
    scrollable(content)
        .direction(Direction::Vertical(
            scrollable::Scrollbar::new().width(3.0).scroller_width(3.0),
        ))
        .style(scrollbar_style)
        .height(Fill)
        .into()
}

/// Creates a flexible, standardized button for modals, supporting optional icons
/// and optional text, while applying consistent spacing, alignment, and configurable padding.
///
/// # Type Parameters
///
/// * `Message`: The type of message the application handles.
///
/// # Parameters
///
/// * `icon`: Optional icon element displayed before the label.
/// * `label`: Optional text displayed on the button.
/// * `on_press`: The message emitted when the button is pressed.
/// * `style`: Visual style applied to the button (Primary, Secondary, Danger).
/// * `padding`: Inner padding applied to the button.
///
/// # Returns
///
/// An `iced::Element` representing the fully styled button with consistent sizing.
pub fn modal_button_with_icon<'a, Message: Clone + 'a>(
    icon: Option<Element<'a, Message>>,
    label: Option<&'a str>,
    on_press: Message,
    style: ButtonStyle,
    padding: f32,
) -> Element<'a, Message> {
    // Determine the style function based on the requested button style
    let style_fn = match style {
        ButtonStyle::Primary => button_primary,
        ButtonStyle::Secondary => button_secondary,
        ButtonStyle::Danger => button_danger,
    };

    let mut content = Row::new().spacing(8).align_y(Alignment::Center);

    if let Some(icon_el) = icon {
        content = content.push(icon_el);
    }

    if let Some(text_label) = label {
        content = content.push(text(text_label).size(font_size_medium()));
    }

    button(content)
        .on_press(on_press)
        .padding(padding)
        .width(Fill)
        .style(style_fn)
        .into()
}

/// Creates a standardized button for use within modals, applying consistent sizing and alignment.
///
/// # Type Parameters
///
/// * `Message`: The type of event that the application handles.
///
/// # Parameters
///
/// * `label`: The text displayed on the button.
/// * `on_press`: The `Message` sent when the button is clicked.
/// * `style`: The visual style to apply (Primary, Secondary, or Danger).
///
/// # Returns
///
/// An `iced::Element` representing the styled button.
pub fn modal_button<'a, Message: Clone + 'a>(
    label: &'a str,
    on_press: Message,
    style: ButtonStyle,
) -> Element<'a, Message> {
    let style_fn = match style {
        ButtonStyle::Primary => button_primary,
        ButtonStyle::Secondary => button_secondary,
        ButtonStyle::Danger => button_danger,
    };

    button(
        text(label)
            .size(font_size_medium())
            .align_x(Alignment::Center),
    )
    .on_press(on_press)
    .padding(PADDING_SMALL)
    .width(Fill)
    .style(style_fn)
    .into()
}

/// Creates a reusable block widget designed for custom text input within modals.
///
/// This block includes a title, a text input field, and optional information/help
/// text beneath the input.
///
/// # Type Parameters
///
/// * `Message`: The type of event that the application handles.
/// * `F`: The closure type for the `on_input` handler.
///
/// # Parameters
///
/// * `title`: The label displayed above the input field.
/// * `placeholder`: The hint text displayed inside the empty input field.
/// * `value`: The current value of the input field.
/// * `on_input`: A function or closure that generates a `Message` when the input content changes.
/// * `on_submit`: The `Message` sent when the user presses Enter/Submit in the input field.
/// * `info_text`: An optional string providing additional guidance or context.
///
/// # Returns
///
/// An `iced::Element` containing the labeled input block.
pub fn modal_text_input<'a, Message: Clone + 'a>(
    title: &'a str,
    placeholder: &str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Option<Message>,
    info_text: Option<String>,
) -> Element<'a, Message> {
    // Configure the base text input widget
    let mut input = text_input(placeholder, value)
        .on_input(on_input)
        .padding(PADDING_MEDIUM)
        .size(font_size_medium())
        .style(text_input_style);

    // Add a submitted message if provided (triggers on an Enter key)
    if let Some(msg) = on_submit {
        input = input.on_submit(msg);
    }

    // Combine label and input in a column
    let mut col = column![
        text(title).size(font_size()).color(COLOR_TEXT_SECONDARY),
        input,
    ];

    // Append helper/info text if available
    if let Some(info) = info_text {
        col = col.push(
            text(info)
                .size(font_size() - 1.0)
                .color(COLOR_TEXT_TERTIARY),
        );
    }

    col.spacing(PADDING_SMALL).into()
}

/// Creates a generic, reusable confirmation dialog modal.
///
/// This modal displays a title, a primary message, an optional secondary message,
/// and two configurable action buttons (Confirm/Cancel).
///
/// # Type Parameters
///
/// * `Message`: The type of event that the application handles.
///
/// # Parameters
///
/// * `title`: The modal's main title (e.g., "Delete Link").
/// * `message`: The primary confirmation question or message.
/// * `second_message`: An optional secondary message for warnings or context.
/// * `confirm_label`: The text for the confirmation button (e.g., "Delete").
/// * `cancel_label`: The text for the cancellation button (e.g., "Cancel").
/// * `on_confirm`: The `Message` sent when the confirmation button is pressed.
/// * `on_cancel`: The `Message` sent when the cancellation button is pressed.
///
/// # Returns
///
/// An `iced::Element` representing the generic confirmation modal.
pub fn generic_confirm_dialog<'a, Message: Clone + 'a>(
    title: &'a str,
    message: String,
    second_message: Option<String>,
    confirm_label: &'a str,
    cancel_label: &'a str,
    on_confirm: Message,
    on_cancel: Message,
) -> Element<'a, Message> {
    let confirm_button = modal_button(confirm_label, on_confirm, ButtonStyle::Danger);
    let cancel_button = modal_button(cancel_label, on_cancel, ButtonStyle::Secondary);

    let title_widget = text(title)
        .size(font_size_title())
        .color(COLOR_TEXT_PRIMARY)
        .into();

    let message_widget = text(message)
        .size(font_size_medium())
        .color(COLOR_TEXT_SECONDARY)
        .into();

    let button_row: Element<Message> = row![cancel_button, confirm_button]
        .spacing(PADDING_MEDIUM)
        .into();

    // Prepare an optional secondary message with tertiary styling
    let second_message_widget: Option<Element<Message>> = second_message.map(|msg| {
        text(msg)
            .size(font_size())
            .color(COLOR_TEXT_TERTIARY)
            .into()
    });

    // Assemble all elements into the final layout
    let mut elements: Vec<Element<Message>> = vec![title_widget, message_widget];

    if let Some(widget) = second_message_widget {
        elements.push(widget);
    }

    elements.push(button_row);

    let content: Element<Message> = column(elements)
        .spacing(PADDING_LARGE)
        .padding(PADDING_LARGE)
        .into();

    container(content)
        .width(MODAL_SIZE)
        .style(modal_style)
        .into()
}
