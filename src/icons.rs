//! The `icons` module provides utility functions for creating scalable vector graphic (SVG)
//! elements used as icons throughout the application interface, specifically for the Iced framework.
//!
//! Each function generates an SVG string with embedded styling (colors and stroke width)
//! and wraps it in an `iced::widget::svg` for easy integration into the UI.

use crate::messages::Message;
use iced::widget::svg;
use iced::{Element, Length};

/// Constant defining the stroke color for all SVG icons.
/// This color should match the primary text color of the application theme.
const SVG_COLOR: &str = "#F2F2F7";
/// Accent color used specifically for active synchronization states.
pub const COLOR_SYNC: &str = "#80CCFF";
/// A bright, desaturated yellow used for favorite icons during mouse hover.
pub const COLOR_FAVORITE_HOVER: &str = "#FFF580";
/// The standard gold color used for active favorite/starred states.
pub const COLOR_FAVORITE: &str = "#FFD700";
/// Muted gray color for inactive or unselected UI elements.
pub const COLOR_UNSELECT: &str = "#B3B3BF";
/// Primary blue accent color used when an element gains focus or hover.
pub const COLOR_FOCUS: &str = "#6699FF";
/// A lighter blue shade for elements that are both active and focused.
pub const COLOR_FOCUS_ACTIVE: &str = "#A3C2FF";

/// Default size for most UI icons (16.0 pixels).
pub const NORMAL_SIZE: f32 = 16.0;
/// Smaller size for secondary UI elements (15.0 pixels).
const SMALL_SIZE: f32 = 15.0;
/// Default stroke width for SVG paths.
const SVG_WIDTH: &str = "2.0";
/// Thinner stroke width for smaller icons to maintain visual clarity.
const SVG_SMALL: &str = "1.8";

/// Creates the **X Icon** (close/cancel).
///
/// This icon is typically used for cancel or close actions.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn x_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
        <line x1="18" y1="6" x2="6" y2="18"/>
        <line x1="6" y1="6" x2="18" y2="18"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **More Horizontal Icon** (three horizontal dots).
///
/// This icon is typically used to represent a menu with additional options.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn more_horizontal_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <circle cx="12" cy="12" r="1"/>
        <circle cx="19" cy="12" r="1"/>
        <circle cx="5" cy="12" r="1"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Edit Icon** (a pencil/pen).
///
/// This icon is typically used for actions like modifying an entry or catalog.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn edit_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/>
        <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Trash Icon** (a waste bin).
///
/// This icon represents the action of deleting or removing an entry.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn trash_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="3 6 5 6 21 6"/>
        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
        <line x1="10" y1="11" x2="10" y2="17"/>
        <line x1="14" y1="11" x2="14" y2="17"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Link Icon** (intertwined chains).
///
/// Used for headers or large displays to represent the core concept of a URL entry.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a **large 48x48** SVG widget.
pub fn link_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/>
        <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(48.0))
        .height(Length::Fixed(48.0))
        .into()
}

/// Creates the **Plus Icon** (a cross/addition sign).
///
/// Typically used to represent the action of adding a new link or catalog.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn plus_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <line x1="12" y1="5" x2="12" y2="19"/>
        <line x1="5" y1="12" x2="19" y2="12"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Folder Icon** (a file folder).
///
/// Used to represent a catalog or a grouped category of links.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn folder_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **External Link Icon** (box with arrow).
///
/// Indicates that clicking the item will open a resource in an external browser.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn external_link_icon<'a>() -> Element<'a, Message> {
    let svg_data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/>
        <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>
        </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Settings Icon** (a gear/cog).
///
/// Represents configuration or settings access.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a 16x16 SVG widget.
pub fn settings_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}" stroke-linecap="round" stroke-linejoin="round">
        <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/>
        <circle cx="12" cy="12" r="3"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Bookmark Icon** (ribbon) with dynamic state coloring.
///
/// Used to indicate desktop shortcuts, changing color based on active and hover states.
///
/// # Parameters
///
/// * `is_active`: Whether the shortcut currently exists on the system.
/// * `is_hovered`: Whether the mouse is hovering the specific action button.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a scalable SVG widget.
pub fn bookmark_icon<'a>(is_active: bool, is_hovered: bool) -> Element<'a, Message> {
    let color = match (is_active, is_hovered) {
        (true, true)  => COLOR_FOCUS_ACTIVE,
        (false, true) => COLOR_FOCUS,
        (true, false) => SVG_COLOR,
        _             => COLOR_UNSELECT,
    };

    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{color}" stroke-width="{SVG_SMALL}" stroke-linecap="round" stroke-linejoin="round">
        <path d="m19 21-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(SMALL_SIZE))
        .height(Length::Fixed(SMALL_SIZE))
        .into()
}

/// Creates the **Cloud Icon**.
///
/// Represents cloud synchronization or remote storage services.
///
/// # Returns
///
/// An `iced::Element<Message>` containing a **large 36x36** SVG widget.
pub fn cloud_icon<'a>() -> Element<'a, Message> {
    let svg_data_string = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -1 26 26"
        fill="none" stroke="{SVG_COLOR}" stroke-width="{SVG_WIDTH}"
        stroke-linecap="round" stroke-linejoin="round">
        <path d="M18 10h-1.26A8 8 0 1 0 9 20h9a5 5 0 0 0 0-10z"/>
    </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data_string.into_bytes()))
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(36.0))
        .into()
}

/// Generates a sync icon with a dynamic rotation angle.
///
/// # Parameters
///
/// * `rotation`: The current rotation angle in degrees (0.0 to 360.0).
/// * `is_syncing`: Whether to use the accent color ([`COLOR_SYNC`]) to indicate activity.
///
/// # Returns
///
/// An `iced::Element<Message>` with a 16x16 SVG widget, potentially rotated and colorized.
pub fn sync_icon<'a, Message>(rotation: f32, is_syncing: bool) -> Element<'a, Message> {
    let color = if is_syncing { COLOR_SYNC } else { SVG_COLOR };

    let svg_data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
        fill="none" stroke="{color}" stroke-width="2"
        stroke-linecap="round" stroke-linejoin="round">
            <g transform="rotate({rotation} 12 12)">
                <path d="M23 4v6h-6M1 20v-6h6"/>
                <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/>
            </g>
        </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data.into_bytes()))
        .width(Length::Fixed(NORMAL_SIZE))
        .height(Length::Fixed(NORMAL_SIZE))
        .into()
}

/// Creates the **Monitor Icon**, used for the WebApp launch action.
///
/// Changes visual feedback based on whether the link is set as a WebApp and mouse proximity.
///
/// # Parameters
///
/// * `is_active`: Whether the link is currently configured as a WebApp.
/// * `is_hovered`: Whether the specific WebApp action button is being hovered.
///
/// # Returns
///
/// An `iced::Element<Message>` containing the monitor SVG widget.
pub fn monitor_icon<'a>(is_active: bool, is_hovered: bool) -> Element<'a, Message> {
    let color = match (is_active, is_hovered) {
        (true, true)  => COLOR_FOCUS_ACTIVE,
        (false, true) => COLOR_FOCUS,
        (true, false) => SVG_COLOR,
        _             => COLOR_UNSELECT,
    };

    let svg_data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
        stroke="{color}" stroke-width="{SVG_SMALL}" stroke-linecap="round" stroke-linejoin="round">
        <path d="M12 17H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-4"/>
        <path d="M12 17v4M8 21h8"/>
        <path d="m9 10 3 3 3-3M12 6v7"/>
        </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data.into_bytes()))
        .width(Length::Fixed(SMALL_SIZE))
        .height(Length::Fixed(SMALL_SIZE))
        .into()
}

/// Creates the **Star Icon**, used to indicate and toggle favorite status.
///
/// Features a solid fill when marked as favorite and distinct yellow shades for hover states.
///
/// # Parameters
///
/// * `is_favorite`: Whether the link is currently marked as a favorite.
/// * `is_hovered`: Whether the specific favorite action button is being hovered.
///
/// # Returns
///
/// An `iced::Element<Message>` containing the star SVG widget.
pub fn star_icon<'a>(is_favorite: bool, is_hovered: bool) -> Element<'a, Message> {
    let color = match (is_favorite, is_hovered) {
        (true, true)  => COLOR_FAVORITE_HOVER,
        (false, true) => COLOR_FAVORITE_HOVER,
        (true, false) => COLOR_FAVORITE,
        _             => COLOR_UNSELECT,
    };
    let fill = if is_favorite { color } else { "none" };

    let svg_data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"
        fill="{fill}" stroke="{color}" stroke-width="{SVG_SMALL}"
        stroke-linecap="round" stroke-linejoin="round">
        <path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>
        </svg>"#
    );

    svg(svg::Handle::from_memory(svg_data.into_bytes()))
        .width(Length::Fixed(SMALL_SIZE))
        .height(Length::Fixed(SMALL_SIZE))
        .into()
}
