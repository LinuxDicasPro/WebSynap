//! Intelligent positioning system for context menus.
//!
//! This module calculates the optimal position to display a context menu,
//! ensuring it remains fully visible within the application window boundaries
//! by adjusting its placement relative to the cursor.

use iced::Size;

/// Represents the physical dimensions of a context menu.
pub struct MenuDimensions {
    /// The width of the menu in pixels.
    pub width: f32,
    /// The height of the menu in pixels.
    pub height: f32,
}

impl MenuDimensions {
    /// Creates a new `MenuDimensions` instance.
    ///
    /// # Parameters
    ///
    /// * `width`: The width in pixels.
    /// * `height`: The height in pixels.
    ///
    /// # Returns
    ///
    /// A new instance of [`MenuDimensions`].
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

/// Calculates the ideal padding offsets to position a context menu near the cursor.
///
/// The function checks if the menu overflows the window boundaries (right or bottom)
/// and flips the orientation (to left or top) if necessary to keep the menu visible.
///
/// # Parameters
///
/// * `cursor_pos`: Current cursor coordinates as a tuple `(x, y)`.
/// * `menu_size`: The estimated dimensions of the menu to be displayed.
/// * `window_size`: The current total size of the application window.
///
/// # Returns
///
/// A tuple representing `(top, right, bottom, left)` padding offsets.
/// These offsets are typically used in a container to position the menu
/// precisely at the cursor location.
pub fn calculate_menu_position(
    cursor_pos: (f32, f32),
    menu_size: MenuDimensions,
    window_size: Size,
) -> (f32, f32, f32, f32) {
    let (cursor_x, cursor_y) = cursor_pos;

    // Safety margin to prevent the menu from touching the window edge
    const SAFETY_MARGIN: f32 = 5.0;

    // Calculate horizontal position: try right, fallback to left if it overflows
    let left = if cursor_x + menu_size.width + SAFETY_MARGIN <= window_size.width {
        cursor_x
    } else {
        // Position to the left of the cursor
        (cursor_x - menu_size.width).max(SAFETY_MARGIN)
    };

    // Calculate vertical position: try bottom, fallback to top if it overflows
    let top = if cursor_y + menu_size.height + SAFETY_MARGIN <= window_size.height {
        cursor_y
    } else {
        // Position above the cursor
        (cursor_y - menu_size.height).max(SAFETY_MARGIN)
    };

    // Returns (top, right, bottom, left)
    (top, 0.0, 0.0, left)
}
