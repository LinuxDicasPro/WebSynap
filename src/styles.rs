//! The `style` module defines the complete color palette, spacing constants,
//! font size helpers, and custom styling rules (widgets, buttons, inputs)
//! for the application, based on the Iced framework's theming capabilities.

use crate::system_fonts::SystemFont;
use iced::widget::scrollable::AutoScroll;
use iced::widget::{button, checkbox, container, pick_list, scrollable, text_input};
use iced::{Background, Border, Color, Shadow, Vector, overlay};

lazy_static::lazy_static! {
    /// Detects and stores the system font size upon application startup.
    pub static ref SYSTEM_FONT: SystemFont = SystemFont::detect();
}

/// Returns a large font size for titles (System Font + 8.0).
///
/// # Returns
///
/// `f32`: The font size for titles.
pub fn font_size_title() -> f32 {
    SYSTEM_FONT.size + 8.0
}

/// Returns a slightly larger font size (System Font + 1.0).
///
/// # Returns
///
/// `f32`: The medium font size.
pub fn font_size_medium() -> f32 {
    SYSTEM_FONT.size + 1.0
}

/// Returns the base system font size.
///
/// # Returns
///
/// `f32`: The base system font size.
pub fn font_size() -> f32 {
    SYSTEM_FONT.size
}

pub const MODAL_SIZE: f32 = 500.0;

pub const PADDING_SMALL: f32 = 8.0;
pub const PADDING_MEDIUM: f32 = 12.0;
pub const PADDING_LARGE: f32 = 20.0;

pub const DANGER_COLOR: Color = Color::from_rgb(0.9, 0.3, 0.3); // Red
pub const DANGER_HOVER: Color = Color::from_rgb(1.0, 0.4, 0.4);
pub const DANGER_ACTIVE: Color = Color::from_rgb(0.8, 0.2, 0.2);

pub const COLOR_ERROR: Color = DANGER_COLOR;
pub const COLOR_SUCCESS: Color = Color::from_rgb(0.29, 0.82, 0.44); // #4AD170
pub const COLOR_WARNING: Color = Color::from_rgb(0.98, 0.71, 0.20); // #FAB533

pub const COLOR_BG_PRIMARY: Color = Color::from_rgb(0.09, 0.09, 0.11); // #171719 (Deepest background)
pub const COLOR_BG_SECONDARY: Color = Color::from_rgb(0.12, 0.12, 0.14); // #1E1E23 (Sidebar/Panels)
pub const COLOR_BG_TERTIARY: Color = Color::from_rgb(0.15, 0.15, 0.17); // #26262B (Input fields/Dropdowns)

pub const COLOR_SURFACE: Color = Color::from_rgb(0.18, 0.18, 0.20); // #2E2E33 (Default button/Card background)
pub const COLOR_SURFACE_HOVER: Color = Color::from_rgb(0.21, 0.21, 0.23); // #35353A (Hover on secondary elements)

pub const COLOR_ACCENT_ACTIVE: Color = Color::from_rgba(0.4, 0.6, 1.0, 0.7); // #6699FF (Pressed)
pub const COLOR_ACCENT_HOVER: Color = Color::from_rgba(0.5, 0.67, 1.0, 0.7); // #80AAFF (Hovered)
pub const COLOR_ACCENT: Color = Color::from_rgba(0.3, 0.5, 0.9, 0.8); // #4D80E6 (Active/Default)

pub const COLOR_TEXT_PRIMARY: Color = Color::from_rgb(0.95, 0.95, 0.97); // #F2F2F7 (Main text)
pub const COLOR_TEXT_SECONDARY: Color = Color::from_rgb(0.7, 0.7, 0.75); // #B3B3BF (Placeholder/Helper text)
pub const COLOR_TEXT_TERTIARY: Color = Color::from_rgb(0.5, 0.5, 0.55); // #80808C (Disabled/Subtle text)

pub const COLOR_BORDER: Color = Color::from_rgb(0.25, 0.25, 0.27); // #404045
pub const COLOR_BORDER_FOCUS: Color = Color::from_rgb(0.4, 0.6, 1.0);
pub const COLOR_BACKDROP: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.5); // Modal overlay
pub const COLOR_DISABLED_BG: Color = Color::from_rgb(0.22, 0.22, 0.25); // Disabled button background

pub const RADIUS_MEDIUM: f32 = 10.0;
pub const BORDER_WIDTH: f32 = 1.0;

/// Returns a subtle shadow style (low opacity, small offset).
///
/// # Returns
///
/// `Shadow`: The subtle shadow style.
pub fn shadow_subtle() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 3.0,
    }
}

/// Returns a small shadow style.
///
/// # Returns
///
/// `Shadow`: The small shadow style.
pub fn shadow_small() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.2),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 8.0,
    }
}

/// Returns a medium shadow style.
///
/// # Returns
///
/// `Shadow`: The medium shadow style.
pub fn shadow_medium() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
        offset: Vector::new(0.0, 4.0),
        blur_radius: 16.0,
    }
}

/// Returns a large shadow style, typically for modals.
///
/// # Returns
///
/// `Shadow`: The large shadow style.
pub fn shadow_large() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.4),
        offset: Vector::new(0.0, 8.0),
        blur_radius: 24.0,
    }
}

/// Helper function to create a standard bordered, rounded container style.
///
/// # Parameters
///
/// * `background_color`: The background color of the container.
/// * `shadow`: The shadow to be applied to the container.
///
/// # Returns
///
/// `container::Style`: The base container style.
fn base_container_style(background_color: Color, shadow: Shadow) -> container::Style {
    container::Style {
        background: Some(background_color.into()),
        border: Border {
            color: COLOR_BORDER,
            width: BORDER_WIDTH,
            radius: RADIUS_MEDIUM.into(),
        },
        shadow,
        ..Default::default()
    }
}

/// Primary container style (used for sidebars/main panels).
///
/// # Parameters
///
/// * `_theme`: The Iced theme (ignored, using custom theme).
///
/// # Returns
///
/// `container::Style`: The primary container style (secondary background, small shadow).
pub fn container_primary(_theme: &iced::Theme) -> container::Style {
    base_container_style(COLOR_BG_SECONDARY, shadow_small())
}

/// Top panel container style.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `container::Style`: The top panel style.
pub fn container_top_panel(_theme: &iced::Theme) -> container::Style {
    base_container_style(COLOR_BG_SECONDARY, shadow_small())
}

/// Modal container style.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `container::Style`: The modal container style (large shadow).
pub fn modal_style(_theme: &iced::Theme) -> container::Style {
    base_container_style(COLOR_BG_SECONDARY, shadow_large())
}

/// Dropdown menu container style.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `container::Style`: The menu container style.
pub fn menu_style(_theme: &iced::Theme) -> container::Style {
    base_container_style(COLOR_BG_SECONDARY, shadow_medium())
}

/// Backdrop overlay style for modals.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `container::Style`: The backdrop overlay style (semi-transparent background).
pub fn backdrop_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(COLOR_BACKDROP.into()),
        ..Default::default()
    }
}

// --- SCROLLBAR STYLES ---

/// Custom scrollbar style compatible with dark theme
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the scrollbar.
///
/// # Returns
///
/// `scrollable::Style`: The custom scrollbar style.
pub fn scrollbar_style(_theme: &iced::Theme, status: scrollable::Status) -> scrollable::Style {
    let scrollbar = scrollable::Rail {
        background: Some(COLOR_BG_SECONDARY.into()),
        border: Border {
            radius: 8.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        scroller: scrollable::Scroller {
            background: Background::Color(match status {
                scrollable::Status::Active { .. } => COLOR_SURFACE,
                scrollable::Status::Hovered { .. } => COLOR_SURFACE_HOVER,
                scrollable::Status::Dragged { .. } => COLOR_ACCENT,
            }),
            border: Border {
                radius: 8.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
        },
    };

    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: scrollbar,
        horizontal_rail: scrollbar,
        gap: None,
        auto_scroll: AutoScroll {
            background: Background::Color(COLOR_SURFACE),
            border: Default::default(),
            shadow: Default::default(),
            icon: Default::default(),
        },
    }
}

/// Helper function to create a base button style for common properties.
///
/// # Parameters
///
/// * `background_color`: The background color of the button.
/// * `text_color`: The color of the text within the button.
/// * `border_color`: The color of the button's border.
/// * `border_width`: The width of the border.
/// * `shadow`: The shadow to be applied.
///
/// # Returns
///
/// `button::Style`: The base button style.
fn base_button(
    background_color: Color,
    text_color: Color,
    border_color: Color,
    border_width: f32,
    shadow: Shadow,
) -> button::Style {
    button::Style {
        background: Some(background_color.into()),
        text_color,
        border: Border {
            color: border_color,
            width: border_width,
            radius: RADIUS_MEDIUM.into(),
        },
        shadow,
        snap: false,
    }
}

/// Primary action button style (Accent color).
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the button.
///
/// # Returns
///
/// `button::Style`: The primary button style.
pub fn button_primary(_theme: &iced::Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => base_button(
            COLOR_ACCENT,
            COLOR_TEXT_PRIMARY,
            COLOR_ACCENT_ACTIVE,
            BORDER_WIDTH,
            shadow_small(),
        ),

        button::Status::Hovered => base_button(
            COLOR_ACCENT_HOVER,
            COLOR_TEXT_PRIMARY,
            COLOR_ACCENT_HOVER,
            BORDER_WIDTH,
            shadow_medium(),
        ),

        button::Status::Pressed => base_button(
            COLOR_ACCENT_ACTIVE,
            COLOR_TEXT_PRIMARY,
            COLOR_ACCENT_ACTIVE,
            BORDER_WIDTH,
            Shadow::default(),
        ),

        button::Status::Disabled => base_button(
            COLOR_DISABLED_BG,
            COLOR_TEXT_TERTIARY,
            COLOR_BORDER,
            BORDER_WIDTH,
            Shadow::default(),
        ),
    }
}

/// Secondary action button style (Surface color).
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the button.
///
/// # Returns
///
/// `button::Style`: The secondary button style.
pub fn button_secondary(_theme: &iced::Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => base_button(
            COLOR_SURFACE,
            COLOR_TEXT_PRIMARY,
            COLOR_BORDER,
            BORDER_WIDTH,
            Shadow::default(),
        ),
        button::Status::Hovered => base_button(
            COLOR_SURFACE_HOVER,
            COLOR_TEXT_PRIMARY,
            COLOR_BORDER_FOCUS,
            BORDER_WIDTH,
            shadow_subtle(),
        ),
        button::Status::Pressed => base_button(
            COLOR_BG_TERTIARY,
            COLOR_TEXT_PRIMARY,
            COLOR_BORDER_FOCUS,
            BORDER_WIDTH,
            Shadow::default(),
        ),
        button::Status::Disabled => base_button(
            COLOR_SURFACE,
            COLOR_TEXT_TERTIARY,
            COLOR_BORDER,
            BORDER_WIDTH,
            Shadow::default(),
        ),
    }
}

/// Secondary button with a blue accent border (for selected items in selection mode).
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the button.
///
/// # Returns
///
/// `button::Style`: The secondary button style with an accent border.
pub fn button_secondary_selected(_theme: &iced::Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => base_button(
            COLOR_SURFACE,
            COLOR_TEXT_PRIMARY,
            COLOR_ACCENT,
            2.0,
            Shadow::default(),
        ),
        button::Status::Hovered => base_button(
            COLOR_SURFACE_HOVER,
            COLOR_TEXT_PRIMARY,
            COLOR_ACCENT_HOVER,
            2.0,
            shadow_subtle(),
        ),
        button::Status::Pressed => base_button(
            COLOR_BG_TERTIARY,
            COLOR_TEXT_PRIMARY,
            COLOR_ACCENT_ACTIVE,
            2.0,
            Shadow::default(),
        ),
        button::Status::Disabled => base_button(
            COLOR_SURFACE,
            COLOR_TEXT_TERTIARY,
            COLOR_BORDER,
            BORDER_WIDTH,
            Shadow::default(),
        ),
    }
}

/// Style for catalog buttons in the sidebar, handling selection state.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the button.
/// * `is_selected`: Indicates whether the catalog is currently selected (true for accent).
///
/// # Returns
///
/// `button::Style`: The catalog button style.
pub fn button_catalog(
    _theme: &iced::Theme,
    status: button::Status,
    is_selected: bool,
) -> button::Style {
    let base_text_color = if status == button::Status::Disabled {
        COLOR_TEXT_TERTIARY
    } else {
        COLOR_TEXT_PRIMARY
    };

    match status {
        button::Status::Active => base_button(
            if is_selected {
                COLOR_ACCENT
            } else {
                COLOR_SURFACE
            },
            base_text_color,
            if is_selected {
                COLOR_ACCENT
            } else {
                COLOR_BORDER
            },
            BORDER_WIDTH,
            shadow_subtle(),
        ),
        button::Status::Hovered => base_button(
            if is_selected {
                COLOR_ACCENT_HOVER
            } else {
                COLOR_SURFACE_HOVER
            },
            COLOR_TEXT_PRIMARY,
            if is_selected {
                COLOR_ACCENT_HOVER
            } else {
                COLOR_BORDER_FOCUS
            },
            BORDER_WIDTH,
            shadow_subtle(),
        ),
        button::Status::Pressed => base_button(
            if is_selected {
                COLOR_ACCENT_ACTIVE
            } else {
                COLOR_BG_TERTIARY
            },
            COLOR_TEXT_PRIMARY,
            if is_selected {
                COLOR_ACCENT_ACTIVE
            } else {
                COLOR_BORDER_FOCUS
            },
            BORDER_WIDTH,
            shadow_subtle(),
        ),
        button::Status::Disabled => base_button(
            COLOR_SURFACE,
            COLOR_TEXT_TERTIARY,
            COLOR_BORDER,
            BORDER_WIDTH,
            Shadow::default(),
        ),
    }
}

/// Danger action button style (Red color).
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the button.
///
/// # Returns
///
/// `button::Style`: The danger (red) button style.
pub fn button_danger(_theme: &iced::Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => base_button(
            DANGER_COLOR,
            COLOR_TEXT_PRIMARY,
            DANGER_COLOR,
            0.0,
            shadow_small(),
        ),
        button::Status::Hovered => base_button(
            DANGER_HOVER,
            COLOR_TEXT_PRIMARY,
            DANGER_HOVER,
            0.0,
            shadow_medium(),
        ),
        button::Status::Pressed => base_button(
            DANGER_ACTIVE,
            COLOR_TEXT_PRIMARY,
            DANGER_ACTIVE,
            0.0,
            Shadow::default(),
        ),
        button::Status::Disabled => base_button(
            COLOR_DISABLED_BG,
            COLOR_TEXT_TERTIARY,
            COLOR_BORDER,
            1.0,
            Shadow::default(),
        ),
    }
}

/// Helper function for standard input border/background.
///
/// # Parameters
///
/// * `background_color`: The background color of the input field.
/// * `border_color`: The border color of the input field.
///
/// # Returns
///
/// `text_input::Style`: The base style for text input.
fn base_input(background_color: Color, border_color: Color) -> text_input::Style {
    text_input::Style {
        background: background_color.into(),
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            width: BORDER_WIDTH,
            color: border_color,
        },
        icon: COLOR_TEXT_SECONDARY,
        placeholder: COLOR_TEXT_TERTIARY,
        value: COLOR_TEXT_PRIMARY,
        selection: COLOR_ACCENT,
    }
}

/// Style for text input fields.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the input field.
///
/// # Returns
///
/// `text_input::Style`: The style for text input fields.
pub fn text_input_style(_theme: &iced::Theme, status: text_input::Status) -> text_input::Style {
    match status {
        text_input::Status::Active { .. } => base_input(COLOR_BG_TERTIARY, COLOR_BORDER),
        text_input::Status::Hovered { .. } => {
            let mut style = base_input(COLOR_BG_TERTIARY, COLOR_TEXT_SECONDARY);
            style.icon = COLOR_TEXT_PRIMARY;
            style
        }
        text_input::Status::Focused { .. } => {
            let mut style = base_input(COLOR_BG_TERTIARY, COLOR_BORDER_FOCUS);
            style.icon = COLOR_TEXT_PRIMARY;
            style
        }
        text_input::Status::Disabled { .. } => text_input::Style {
            background: COLOR_BG_PRIMARY.into(),
            border: Border {
                radius: RADIUS_MEDIUM.into(),
                width: BORDER_WIDTH,
                color: COLOR_BORDER,
            },
            icon: COLOR_TEXT_TERTIARY,
            placeholder: COLOR_TEXT_TERTIARY,
            value: COLOR_TEXT_TERTIARY,
            selection: COLOR_TEXT_TERTIARY,
        },
    }
}

/// Helper function for standard pick list border/background.
///
/// # Parameters
///
/// * `border_color`: The border color of the pick list.
/// * `handle_color`: The color of the handle icon (arrow).
///
/// # Returns
///
/// `pick_list::Style`: The base style for pick lists.
fn base_pick_list(border_color: Color, handle_color: Color) -> pick_list::Style {
    pick_list::Style {
        text_color: COLOR_TEXT_PRIMARY,
        placeholder_color: COLOR_TEXT_SECONDARY,
        handle_color,
        background: COLOR_BG_TERTIARY.into(),
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            width: BORDER_WIDTH,
            color: border_color,
        },
    }
}

/// Style for a pick list (dropdown) widgets.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the pick list.
///
/// # Returns
///
/// `pick_list::Style`: The style for the selection widget (dropdown).
pub fn pick_list_style(_theme: &iced::Theme, status: pick_list::Status) -> pick_list::Style {
    match status {
        pick_list::Status::Active { .. } => base_pick_list(COLOR_BORDER, COLOR_TEXT_SECONDARY),
        pick_list::Status::Hovered { .. } => {
            base_pick_list(COLOR_TEXT_SECONDARY, COLOR_TEXT_PRIMARY)
        }
        pick_list::Status::Opened { .. } => base_pick_list(COLOR_BORDER_FOCUS, COLOR_ACCENT),
    }
}

/// Style for the overlay menu that appears when a pick list is opened
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `overlay::menu::Style`: The appearance of the dropdown menu overlay.
pub fn pick_list_menu(_theme: &iced::Theme) -> overlay::menu::Style {
    overlay::menu::Style {
        text_color: COLOR_TEXT_PRIMARY,
        background: COLOR_BG_SECONDARY.into(),
        border: Border {
            width: BORDER_WIDTH,
            color: COLOR_BORDER,
            radius: RADIUS_MEDIUM.into(),
        },
        selected_text_color: COLOR_TEXT_PRIMARY,
        selected_background: COLOR_ACCENT.into(),
        shadow: Default::default(),
    }
}

/// Checkbox style following the application's color palette.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
/// * `status`: The current interactive state of the checkbox.
/// * `is_checked`: Whether the checkbox is currently checked.
///
/// # Returns
///
/// `checkbox::Style`: The styled checkbox appearance.
pub fn checkbox_style(_theme: &iced::Theme, status: checkbox::Status) -> checkbox::Style {
    let base_radius = 4.0;

    match status {
        checkbox::Status::Active { is_checked } => checkbox::Style {
            background: if is_checked {
                COLOR_ACCENT
            } else {
                COLOR_BG_TERTIARY
            }
            .into(),
            icon_color: COLOR_TEXT_PRIMARY,
            border: Border {
                radius: base_radius.into(),
                width: BORDER_WIDTH,
                color: if is_checked {
                    COLOR_ACCENT
                } else {
                    COLOR_BORDER
                },
            },
            text_color: Some(COLOR_TEXT_PRIMARY),
        },
        checkbox::Status::Hovered { is_checked } => checkbox::Style {
            background: if is_checked {
                COLOR_ACCENT_HOVER
            } else {
                COLOR_SURFACE_HOVER
            }
            .into(),
            icon_color: COLOR_TEXT_PRIMARY,
            border: Border {
                radius: base_radius.into(),
                width: BORDER_WIDTH,
                color: if is_checked {
                    COLOR_ACCENT_HOVER
                } else {
                    COLOR_BORDER_FOCUS
                },
            },
            text_color: Some(COLOR_TEXT_PRIMARY),
        },
        checkbox::Status::Disabled { .. } => checkbox::Style {
            background: COLOR_DISABLED_BG.into(),
            icon_color: COLOR_TEXT_TERTIARY,
            border: Border {
                radius: base_radius.into(),
                width: BORDER_WIDTH,
                color: COLOR_BORDER,
            },
            text_color: Some(COLOR_TEXT_TERTIARY),
        },
    }
}

/// Returns a transparent button style with no borders or shadows.
///
/// Primarily used for icon-only action buttons to maintain a clean UI while handling hover states.
///
/// # Parameters
///
/// * `_theme`: Reference to the current application theme.
/// * `_status`: The interaction status (Active, Hovered, etc.) of the button.
///
/// # Returns
///
/// A [`button::Style`] with transparent background and primary text color.
pub fn button_invisible(_theme: &iced::Theme, _status: button::Status) -> button::Style {
    base_button(
        Color::TRANSPARENT,
        COLOR_TEXT_PRIMARY,
        Color::TRANSPARENT,
        0.0,
        Shadow::default(),
    )
}

/// Style for tooltip containers.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `container::Style`: The appearance of the tooltip balloon.
pub fn tooltip_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(COLOR_BG_TERTIARY.into()),
        text_color: Some(COLOR_TEXT_PRIMARY),
        border: Border {
            color: COLOR_BORDER,
            width: BORDER_WIDTH,
            radius: RADIUS_MEDIUM.into(),
        },
        shadow: shadow_small(),
        ..Default::default()
    }
}

/// Tooltip style without borders, matching icon aesthetics.
///
/// # Parameters
///
/// * `_theme`: The Iced theme.
///
/// # Returns
///
/// `container::Style`: The appearance of the custom tooltip balloon.
pub fn tooltip_icon_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(COLOR_SURFACE_HOVER.into()),
        text_color: Some(COLOR_TEXT_SECONDARY),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS_MEDIUM.into(),
        },
        shadow: Shadow::default(),
        ..Default::default()
    }
}
