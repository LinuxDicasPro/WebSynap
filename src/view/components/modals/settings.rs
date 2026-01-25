//! The main entry point for the WebSynap application settings interface.
//!
//! This module defines the UI components for the settings modal, allowing users
//! to manage browser preferences, opening modes, and cloud synchronization via rclone.

use crate::browser_option::{BROWSER_OPTIONS, BrowserOption, ENGINE_OPTIONS, selected_browser};
use crate::messages::Message;
use crate::state::AppState;
use crate::styles::{
    COLOR_ERROR, COLOR_SUCCESS, COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, COLOR_TEXT_TERTIARY,
    COLOR_WARNING, MODAL_SIZE, PADDING_LARGE, PADDING_MEDIUM, PADDING_SMALL, checkbox_style,
    font_size, font_size_title, modal_style,
};
use crate::view::components::OpenModeOption;
use crate::view::components::modals::{
    ButtonStyle, SettingsTab, default_scrollable, modal_button, modal_pick_list, modal_text_input,
    tab_button,
};
use iced::widget::{checkbox, column, container, row, text};
use iced::{Element, Fill, Padding};

/// Creates the modal window for application settings.
///
/// This modal allows users to configure preferences like the default browser, open mode, and rclone sync.
///
/// # Parameters
///
/// * `state`: A reference to the current application state, used to read and display the current settings.
///
/// # Returns
///
/// An `iced::Element` representing the complete Settings modal.
pub fn settings_modal(state: &AppState) -> Element<Message> {
    let tab_bar = row![
        tab_button("General", SettingsTab::General, state.active_tab),
        tab_button("Cloud Sync", SettingsTab::Cloud, state.active_tab),
    ]
    .spacing(PADDING_MEDIUM)
    .width(Fill);

    // Container for the scrollable list of configuration options
    let mut scrollable_settings = column![].spacing(PADDING_LARGE).padding(Padding {
        top: 0.0,
        right: PADDING_MEDIUM,
        bottom: 0.0,
        left: 0.0,
    });

    match state.active_tab {
        SettingsTab::General => {
            let mut installed_browsers: Vec<BrowserOption> = BROWSER_OPTIONS
                .iter()
                .filter(|b| b.is_installed())
                .cloned()
                .collect();

            if let Some(custom_opt) = BROWSER_OPTIONS.iter().find(|b| b.id == "custom") {
                installed_browsers.push(custom_opt.clone());
            }

            // Dropdown selector for choosing the default system browser
            let browser_selector = modal_pick_list(
                installed_browsers,
                selected_browser(&state.default_browser),
                |option: BrowserOption| {
                    Message::DefaultBrowserChanged(option.id.parse().unwrap_or_default())
                },
                "Select a browser",
            );

            // List of available window opening modes (e.g., normal browser tab or standalone webapp)
            let open_mode_options = vec![
                OpenModeOption {
                    id: "normal".to_string(),
                    name: "Normal Window".to_string(),
                },
                OpenModeOption {
                    id: "webapp".to_string(),
                    name: "Web App Mode".to_string(),
                },
            ];

            // Find the currently active open mode based on the application state
            let selected_open_mode = open_mode_options
                .iter()
                .find(|opt| opt.id == state.default_open_mode)
                .cloned();

            // Dropdown selector for the default opening mode
            let open_mode_selector = modal_pick_list(
                open_mode_options,
                selected_open_mode,
                |option: OpenModeOption| Message::DefaultOpenModeChanged(option.id),
                "Select open mode",
            );

            // Retrieves the custom command/path for the currently selected browser
            let custom_command_value = &state.custom_browser_path;

            scrollable_settings = scrollable_settings.push(
                column![
                    text("Default Browser")
                        .size(font_size())
                        .color(COLOR_TEXT_SECONDARY),
                    browser_selector,
                    text("Choose which browser to use when opening links")
                        .size(font_size() - 1.0)
                        .color(COLOR_TEXT_TERTIARY),
                ]
                .spacing(PADDING_SMALL),
            );

            if state.default_browser == "custom" {
                scrollable_settings = scrollable_settings.push(modal_text_input(
                    "Custom Browser Path (Optional)",
                    "e.g., /usr/bin/browser-binary",
                    custom_command_value,
                    |cmd| Message::CustomCommandChanged(cmd),
                    None,
                    Some("Custom binary path. Parameters are set by Open Mode.".to_string()),
                ));

                let selected_engine = ENGINE_OPTIONS
                    .iter()
                    .find(|opt| opt.id == state.custom_browser_base)
                    .cloned();

                scrollable_settings = scrollable_settings.push(
                    column![
                        text("Browser Engine")
                            .size(font_size())
                            .color(COLOR_TEXT_SECONDARY),
                        modal_pick_list(
                            ENGINE_OPTIONS,
                            selected_engine,
                            |option| Message::CustomBrowserBaseChanged(option.id),
                            "Select engine type",
                        ),
                        text("This tells WebSynap which flags to use (like --app for Chromium)")
                            .size(font_size() - 1.0)
                            .color(COLOR_TEXT_TERTIARY),
                    ]
                    .spacing(PADDING_SMALL),
                );
            }

            // Append the open mode selector to the settings column
            scrollable_settings = scrollable_settings.push(
                column![
                    text("Default Open Mode")
                        .size(font_size())
                        .color(COLOR_TEXT_SECONDARY),
                    open_mode_selector,
                    text("Normal opens in a regular tab, Web App opens without browser UI")
                        .size(font_size() - 1.0)
                        .color(COLOR_TEXT_TERTIARY),
                ]
                .spacing(PADDING_SMALL),
            );
        }
        SettingsTab::Cloud => {
            // Rclone Cloud Synchronization section header
            scrollable_settings = scrollable_settings.push(
                column![
                    text("Cloud Synchronization (Rclone)")
                        .size(font_size() + 2.0)
                        .color(COLOR_TEXT_PRIMARY),
                ]
                .spacing(PADDING_SMALL),
            );

            // Conditional rendering based on Rclone installation and configuration status
            if let Some(Err(ref error)) = state.rclone_status {
                // Display error message if rclone is not found or fails to run
                scrollable_settings = scrollable_settings.push(
                    column![
                text(error)
                    .size(font_size())
                    .color(COLOR_ERROR),
                text("Please install rclone from https://rclone.org and configure it using 'rclone config'")
                    .size(font_size() - 1.0)
                    .color(COLOR_TEXT_TERTIARY),
            ]
                        .spacing(PADDING_SMALL),
                );
            } else {
                if state.available_remotes.is_empty() {
                    // Suggest configuration if rclone is installed but no remotes exist
                    scrollable_settings = scrollable_settings.push(
                        column![
                            text("No remotes configured")
                                .size(font_size())
                                .color(COLOR_WARNING),
                            text("Configure a remote using 'rclone config' in your terminal")
                                .size(font_size() - 1.0)
                                .color(COLOR_TEXT_TERTIARY),
                        ]
                        .spacing(PADDING_SMALL),
                    );
                } else {
                    // Display success message and remote selection dropdown
                    scrollable_settings = scrollable_settings.push(
                        column![
                            text("Rclone is installed and configured")
                                .size(font_size() - 1.0)
                                .color(COLOR_SUCCESS),
                        ]
                        .spacing(PADDING_SMALL),
                    );

                    let selected_remote = state
                        .available_remotes
                        .iter()
                        .find(|r| r == &&state.remote_name)
                        .cloned();

                    let remote_selector = modal_pick_list(
                        state.available_remotes.clone(),
                        selected_remote,
                        |remote: String| Message::RemoteNameChanged(remote),
                        "Select a remote",
                    );

                    scrollable_settings = scrollable_settings.push(
                        column![
                            text("Remote Name")
                                .size(font_size())
                                .color(COLOR_TEXT_SECONDARY),
                            remote_selector,
                            text("Select the rclone remote to sync your WebSynap configuration")
                                .size(font_size() - 1.0)
                                .color(COLOR_TEXT_TERTIARY),
                        ]
                        .spacing(PADDING_SMALL),
                    );

                    // Toggle for switching between automatic and manual rclone synchronization
                    let manual_checkbox = checkbox(state.manual_sync)
                        .label("Manual Sync Mode")
                        .on_toggle(Message::ManualSyncChanged)
                        .style(checkbox_style)
                        .size(18)
                        .text_size(font_size());

                    scrollable_settings = scrollable_settings.push(
                        column![
                    manual_checkbox,
                    text("When disabled, changes are automatically synced. When enabled, use the sync button manually.")
                        .size(font_size() - 1.0)
                        .color(COLOR_TEXT_TERTIARY),
                ]
                            .spacing(PADDING_SMALL),
                    );
                }
            }
        }
    }

    // Final composition of the modal layout, including header and footer buttons
    let modal_content = column![
        column![
            text("Settings")
                .size(font_size_title())
                .color(COLOR_TEXT_PRIMARY),
            text("Configure your WebSynap preferences")
                .size(font_size() - 2.0)
                .color(COLOR_TEXT_SECONDARY),
        ]
        .spacing(PADDING_SMALL / 2.0),
        tab_bar,
        default_scrollable(scrollable_settings),
        row![modal_button(
            "Close",
            Message::CloseMenus,
            ButtonStyle::Primary
        ),]
        .width(200)
        .spacing(PADDING_SMALL),
    ]
    .spacing(PADDING_LARGE)
    .padding(PADDING_LARGE);

    container(modal_content)
        .width(MODAL_SIZE)
        .height(MODAL_SIZE - 80.0)
        .style(modal_style)
        .into()
}
