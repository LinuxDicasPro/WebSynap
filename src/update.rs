//! This module contains the core update logic for the WebSynap application.
//!
//! It follows the Model-View-Update (MVU) pattern, where the `update` function
//! serves as the central point for state transitions based on user interactions
//! and system events.

use crate::browser_option::{open_link_with_browser, sanitize_filename};
use crate::config_models::{Catalog, Link};
use crate::desktop_shortcuts::DesktopShortcuts;
use crate::icon_downloader;
use crate::messages::Message;
use crate::rclone_manager::{RcloneManager, SyncStatus};
use crate::state::{ALL_CATALOG_ID, AppState, FAVORITES_ID, SelectionModeType, UNCATEGORIZED_ID};
use iced::keyboard::key::Named;
use iced::widget::operation::{focus_next, focus_previous};
use iced::{Event, Task, futures, keyboard, mouse};
use std::thread;

/// The central update function in the Iced architecture.
///
/// It processes incoming messages, modifies the application state accordingly,
/// and returns any necessary asynchronous tasks.
///
/// # Parameters
///
/// * `state`: A mutable reference to the application's entire state ([`AppState`]).
/// * `message`: The action or event triggered by the user or the system ([`Message`]).
///
/// # Returns
///
/// Returns a [`Task<Message>`] representing an asynchronous operation to be executed.
/// If no background task is required, it returns `Task::none()`.
pub fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        // Loads a link icon into the application's runtime cache.
        Message::LoadLinkIcon(title, bytes) => {
            state.cache_link_icon(title, bytes);
        }
        // Handles low-level system events, such as tracking mouse cursor movement.
        Message::EventOccurred(event) => match event {
            Event::Mouse(mouse_event) => match mouse_event {
                mouse::Event::CursorMoved { position } => {
                    state.cursor_position = Some(position);
                }
                _ => {}
            },
            _ => {}
        },
        // Toggles the visibility of the primary "Add" menu.
        Message::AddButtonPressed => {
            state.show_add_menu = !state.show_add_menu;
        }
        // Filters the link display by selecting a specific catalog.
        Message::SelectCatalog(catalog_id) => {
            state.selected_catalog_id = catalog_id;
            state.selection_mode = false;
            state.selected_links.clear();
        }
        // Triggers the catalog-specific context menu.
        Message::ShowCatalogContextMenu(catalog_id) => {
            state.show_catalog_context_menu = true;
            state.context_menu_catalog_id = catalog_id;
            if let Some(position) = state.cursor_position {
                state.context_menu_position = (position.x, position.y);
            }
        }
        // Triggers the link-specific context menu if not in selection mode.
        Message::ShowLinkContextMenu(link_index) => {
            if !state.selection_mode {
                state.show_link_context_menu = true;
                state.context_menu_link_index = link_index;
                if let Some(position) = state.cursor_position {
                    state.context_menu_position = (position.x, position.y);
                }
            }
        }
        // Responds to window resize events to update the layout state.
        Message::WindowResized(size) => {
            println!(
                "[DEBUG UPDATE] Window resized to {}x{}",
                size.width, size.height
            );
            state.window_size = size;
        }
        // Opens the modal to create a new catalog.
        Message::ShowAddCatalog => {
            state.show_add_menu = false;
            state.show_add_catalog_modal = true;
            state.new_catalog_name.clear();
        }
        // Opens the modal to create a new link.
        Message::ShowAddLink => {
            state.show_add_menu = false;
            state.show_add_link_modal = true;
            state.new_link_title.clear();
            state.new_link_url.clear();
            state.new_link_catalog_id = state.selected_catalog_id.clone();
            state.new_link_use_wikimedia = false;
        }
        // Opens the modal to rename an existing catalog.
        Message::ShowRenameCatalog(catalog_id) => {
            state.show_catalog_context_menu = false;
            state.show_rename_catalog_modal = true;
            state.rename_catalog_id = catalog_id.clone();

            if let Some(catalog) = state.catalogs.iter().find(|c| c.id == catalog_id) {
                state.rename_catalog_name = catalog.name.clone();
            }
        }
        // Opens the deletion confirmation for a catalog.
        Message::ShowDeleteCatalog(catalog_id) => {
            state.show_catalog_context_menu = false;
            state.show_delete_catalog_modal = true;
            state.delete_catalog_id = catalog_id;
        }
        // Opens the modal to edit an existing link's details.
        Message::ShowEditLink(link_index) => {
            state.show_link_context_menu = false;
            state.show_edit_link_modal = true;
            state.edit_link_index = link_index;

            if let Some(link) = state.links.get(link_index) {
                state.edit_link_title = link.title.clone();
                state.edit_link_url = link.url.clone();
                state.edit_link_catalog_id = link.catalog_id.clone();
                state.edit_link_use_wikimedia = link.use_wikimedia;
                state.edit_link_original_use_wikimedia = link.use_wikimedia;
            }
        }
        // Opens the deletion confirmation for a specific link.
        Message::ShowDeleteLink(link_index) => {
            state.show_link_context_menu = false;
            state.show_delete_link_modal = true;
            state.delete_link_index = link_index;
        }
        // Toggles the multi-selection menu for bulk actions.
        Message::ShowMultiSelectionMenu => {
            state.show_multi_selection_menu = !state.show_multi_selection_menu;
        }
        // Toggles the creation or removal of a Linux desktop shortcut for a link.
        Message::ToggleShortcut(link_index) => {
            state.show_link_context_menu = false;

            if let Some(link) = state.links.get_mut(link_index) {
                if link.is_shortcut {
                    if let Err(e) = DesktopShortcuts::remove_shortcut(&link.title) {
                        eprintln!("[WARNING UPDATE] Failed to remove desktop shortcut: {}", e);
                    }
                    link.is_shortcut = false;
                } else {
                    let command_path = state
                        .custom_commands
                        .get_command(state.default_browser.as_str())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.as_str());

                    if let Err(e) = DesktopShortcuts::create_shortcut(
                        &link.title,
                        &link.url,
                        &state.default_browser,
                        link.is_webapp,
                        command_path,
                    ) {
                        eprintln!("[WARNING UPDATE] Failed to create desktop shortcut: {}", e);
                    } else {
                        link.is_shortcut = true;
                    }
                }

                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                }
            }
        }
        // Closes all active menus and modals.
        Message::CloseMenus => {
            state.show_add_menu = false;
            state.show_add_catalog_modal = false;
            state.show_add_link_modal = false;
            state.show_rename_catalog_modal = false;
            state.show_delete_catalog_modal = false;
            state.show_catalog_context_menu = false;
            state.show_edit_link_modal = false;
            state.show_delete_link_modal = false;
            state.show_link_context_menu = false;
            state.show_settings_modal = false;
            state.show_move_links_modal = false;
            state.show_multi_selection_menu = false;
            state.show_delete_selected_modal = false;
            state.show_recovery_modal = false;
        }
        // Updates the draft name for a new catalog.
        Message::NewCatalogNameChanged(name) => {
            state.new_catalog_name = name;
        }
        // Persists a new catalog to the state and configuration.
        Message::SaveCatalog => {
            if !state.new_catalog_name.is_empty() {
                println!(
                    "[DEBUG UPDATE] Saving new catalog: {}",
                    state.new_catalog_name
                );
                let new_catalog = Catalog::new(state.new_catalog_name.clone());
                state.catalogs.push(new_catalog);

                state
                    .catalogs
                    .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

                state.new_catalog_name.clear();
                state.show_add_catalog_modal = false;

                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                }
            }
        }
        // Updates draft metadata for a new link.
        Message::NewLinkTitleChanged(title) => {
            state.new_link_title = title;
        }
        Message::NewLinkUrlChanged(url) => {
            state.new_link_url = url;
        }
        Message::NewLinkCatalogChanged(catalog_id) => {
            state.new_link_catalog_id = catalog_id;
        }
        Message::NewLinkUseWikimediaChanged(use_wikimedia) => {
            state.new_link_use_wikimedia = use_wikimedia;
        }
        // Persists a new link and triggers an asynchronous icon download.
        Message::SaveLink => {
            if !state.new_link_title.is_empty() && !state.new_link_url.is_empty() {
                println!("[DEBUG UPDATE] Saving new link: {}", state.new_link_title);
                let catalog_id = state.new_link_catalog_id.clone();

                let url = if !state.new_link_url.starts_with("http://")
                    && !state.new_link_url.starts_with("https://")
                {
                    format!("https://{}", state.new_link_url)
                } else {
                    state.new_link_url.clone()
                };

                let mut new_link = Link::new(state.new_link_title.clone(), url.clone(), catalog_id);
                new_link.is_webapp = state.default_open_mode == "webapp";

                println!(
                    "[DEBUG UPDATE] New link '{}' created with is_webapp = {} (from default_open_mode: {})",
                    new_link.title, new_link.is_webapp, state.default_open_mode
                );

                let link_title_clone = new_link.title.clone();
                let link_url_clone = new_link.url.clone();
                let use_wikimedia = state.new_link_use_wikimedia;

                state.links.push(new_link);
                state.new_link_title.clear();
                state.new_link_url.clear();
                state.new_link_use_wikimedia = false;
                state.show_add_link_modal = false;

                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                }

                return Task::perform(
                    async move {
                        if let Ok(path) = icon_downloader::download_favicon_and_get_path(
                            &link_title_clone,
                            &link_url_clone,
                            use_wikimedia,
                        ) {
                            if let Ok(bytes) = std::fs::read(&path) {
                                return Message::LoadLinkIcon(link_title_clone, bytes);
                            }
                        }
                        Message::UpdateWindow
                    },
                    |msg| msg,
                );
            }
        }
        // Updates the new name buffer for a catalog renaming operation.
        Message::RenameCatalogNameChanged(name) => {
            state.rename_catalog_name = name;
        }
        // Applies the catalog name change and re-sorts the list.
        Message::SaveRenamedCatalog => {
            if !state.rename_catalog_name.is_empty() {
                if let Some(catalog) = state
                    .catalogs
                    .iter_mut()
                    .find(|c| c.id == state.rename_catalog_id)
                {
                    println!(
                        "[DEBUG UPDATE] Renaming catalog to: {}",
                        state.rename_catalog_name
                    );
                    catalog.name = state.rename_catalog_name.clone();

                    state
                        .catalogs
                        .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

                    if let Err(e) = state.save_to_config() {
                        eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                    }
                }

                state.show_rename_catalog_modal = false;
                state.rename_catalog_name.clear();
                state.rename_catalog_id.clear();
            }
        }
        // Removes a catalog and moves its associated links to the uncategorized section.
        Message::ConfirmDeleteCatalog => {
            println!(
                "[DEBUG UPDATE] Deleting catalog ID: {}",
                state.delete_catalog_id
            );
            state.catalogs.retain(|c| c.id != state.delete_catalog_id);

            for link in &mut state.links {
                if link.catalog_id == state.delete_catalog_id {
                    link.catalog_id = UNCATEGORIZED_ID.to_string();
                }
            }

            if state.selected_catalog_id == state.delete_catalog_id {
                state.selected_catalog_id = ALL_CATALOG_ID.to_string();
            }

            state.show_delete_catalog_modal = false;
            state.delete_catalog_id.clear();

            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error to save config: {}", e);
            }
        }
        // Updates the link editing buffers.
        Message::EditLinkTitleChanged(title) => {
            state.edit_link_title = title;
        }
        Message::EditLinkUrlChanged(url) => {
            state.edit_link_url = url;
        }
        Message::EditLinkCatalogChanged(catalog_id) => {
            state.edit_link_catalog_id = catalog_id;
        }
        Message::EditLinkUseWikimediaChanged(use_wikimedia) => {
            state.edit_link_use_wikimedia = use_wikimedia;
        }
        // Saves modifications to a link, handling title changes, and icon updates.
        Message::SaveEditedLink => {
            if !state.edit_link_title.is_empty() && !state.edit_link_url.is_empty() {
                let old_title = state.links[state.edit_link_index].title.clone();
                let old_catalog_id = state.links[state.edit_link_index].catalog_id.clone();
                let had_shortcut = state.links[state.edit_link_index].is_shortcut;
                let use_wikimedia = state.edit_link_use_wikimedia;

                println!(
                    "[DEBUG UPDATE] Updating link: from '{}' to '{}'",
                    old_title, state.edit_link_title
                );

                let is_webapp = state.links[state.edit_link_index].is_webapp;
                let link = &mut state.links[state.edit_link_index];

                let url = if !state.edit_link_url.starts_with("http://")
                    && !state.edit_link_url.starts_with("https://")
                {
                    format!("https://{}", state.edit_link_url)
                } else {
                    state.edit_link_url.clone()
                };

                link.title = state.edit_link_title.clone();
                link.url = url.clone();
                link.catalog_id = state.edit_link_catalog_id.clone();
                link.use_wikimedia = use_wikimedia;

                let link_title_clone = link.title.clone();
                let link_url_clone = link.url.clone();
                let title_changed = old_title != link_title_clone;
                let catalog_changed = old_catalog_id != state.edit_link_catalog_id;

                if catalog_changed {
                    if state.selected_catalog_id == UNCATEGORIZED_ID {
                        if !state.has_uncategorized_links() {
                            state.selected_catalog_id = ALL_CATALOG_ID.to_string();
                            println!(
                                "[DEBUG UPDATE] Switched to All catalog (no more uncategorized links)"
                            );
                        }
                    }
                }

                if title_changed {
                    state.remove_link_icon(&old_title);

                    if let Err(e) =
                        icon_downloader::rename_icon_on_disk(&old_title, &link_title_clone)
                    {
                        eprintln!("[WARNING UPDATE] Failed to rename icon on disk: {}", e);
                    }

                    if let Ok(cache_dir) = icon_downloader::get_thumb_cache_dir() {
                        let new_icon_path = cache_dir.join(format!(
                            "{}.png",
                            sanitize_filename(&link_title_clone, true)
                        ));
                        if new_icon_path.exists() {
                            if let Ok(bytes) = std::fs::read(&new_icon_path) {
                                state.cache_link_icon(link_title_clone.clone(), bytes);
                            }
                        }
                    }

                    if had_shortcut {
                        let command_path = state
                            .custom_commands
                            .get_command(state.default_browser.as_str())
                            .filter(|s| !s.is_empty())
                            .map(|s| s.as_str());

                        if let Err(e) = DesktopShortcuts::update_shortcut(
                            &old_title,
                            &link_title_clone,
                            &link_url_clone,
                            &state.default_browser,
                            is_webapp,
                            command_path,
                        ) {
                            eprintln!("[WARNING UPDATE] Failed to update desktop shortcut: {}", e);
                        }
                    }
                }

                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                }

                state.show_edit_link_modal = false;
                state.edit_link_title.clear();
                state.edit_link_url.clear();
                state.edit_link_catalog_id.clear();
                state.edit_link_use_wikimedia = false;

                if use_wikimedia != state.edit_link_original_use_wikimedia {
                    return Task::perform(
                        async move {
                            if let Ok(path) = icon_downloader::download_favicon_and_get_path(
                                &link_title_clone,
                                &link_url_clone,
                                use_wikimedia,
                            ) {
                                if let Ok(bytes) = std::fs::read(&path) {
                                    return Message::LoadLinkIcon(link_title_clone, bytes);
                                }
                            }
                            Message::UpdateWindow
                        },
                        |msg| msg,
                    );
                }
            }
        }
        // Permanently removes a link, including its cached icons and desktop shortcuts.
        Message::ConfirmDeleteLink => {
            if state.delete_link_index < state.links.len() {
                let link_title = state.links[state.delete_link_index].title.clone();
                println!("[DEBUG UPDATE] Permanently deleting link: {}", link_title);
                let is_shortcut = state.links[state.delete_link_index].is_shortcut;

                if is_shortcut {
                    if let Err(e) = DesktopShortcuts::remove_shortcut(&link_title) {
                        eprintln!("[WARNING UPDATE] Failed to remove desktop shortcut: {}", e);
                    }
                }

                if let Err(e) = icon_downloader::remove_icon_from_disk(&link_title) {
                    eprintln!("[WARNING UPDATE] Failed to remove icon from disk: {}", e);
                }

                state.remove_link_icon(&link_title);
                state.links.remove(state.delete_link_index);

                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                }
            }

            if state.selected_catalog_id == UNCATEGORIZED_ID && !state.has_uncategorized_links() {
                state.selected_catalog_id = ALL_CATALOG_ID.to_string();
            }

            state.show_delete_link_modal = false;
        }
        // Opens the specified URL in the system's default browser.
        Message::OpenLink(url) => {
            if !state.selection_mode {
                println!("[DEBUG UPDATE] Opening URL: {}", url);

                // Encontra o link pelo URL para verificar configurações
                let link_data = state
                    .links
                    .iter()
                    .find(|l| l.url == url)
                    .map(|l| (l.is_webapp, l.title.clone()));

                if let Some((is_webapp, title)) = link_data {
                    println!(
                        "[DEBUG UPDATE] Link '{}' - WebApp mode: {}",
                        title, is_webapp
                    );
                    println!("[DEBUG UPDATE] Default browser: {}", state.default_browser);

                    let open_mode = if is_webapp {
                        "webapp"
                    } else {
                        state.default_open_mode.as_str()
                    };

                    println!("[DEBUG UPDATE] Opening in mode: {}", open_mode);

                    let custom_command = state
                        .custom_commands
                        .get_command(state.default_browser.as_str())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.as_str());

                    if let Err(e) = open_link_with_browser(
                        &title,
                        &url,
                        &state.default_browser,
                        is_webapp,
                        custom_command,
                    ) {
                        eprintln!("[WARNING UPDATE] Failed to open link: {}", e);
                        if let Err(e2) = open::that(&url) {
                            eprintln!("[WARNING UPDATE] Fallback also failed: {}", e2);
                        }
                    }
                } else {
                    println!("[DEBUG UPDATE] Link not found in state, using system default");
                    if let Err(e) = open::that(&url) {
                        eprintln!("[WARNING UPDATE] Failed to open link: {}", e);
                    }
                }
            }
        }
        // Opens the global application settings modal.
        Message::ShowSettings => {
            state.show_settings_modal = true;
        }
        // Updates the application's default browser preference.
        Message::DefaultBrowserChanged(browser) => {
            state.default_browser = browser;
            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error to save config: {}", e);
            }
        }
        // Updates the preferred opening mode (windowed vs. webapp).
        Message::DefaultOpenModeChanged(mode) => {
            state.default_open_mode = mode;
            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error to save config: {}", e);
            }
        }
        // Enables or disables the link selection mode for bulk operations.
        Message::ToggleSelectionMode => {
            state.selection_mode = !state.selection_mode;
            if !state.selection_mode {
                state.selected_links.clear();
                state.selection_mode_type = SelectionModeType::None;
            }
        }
        // Toggles a specific link index within the current selection set.
        Message::ToggleLinkSelection(index) => {
            if state.selection_mode {
                if state.selected_links.contains(&index) {
                    state.selected_links.remove(&index);
                } else {
                    state.selected_links.insert(index);
                }
            }
        }
        // Selects all links that meet the current filter criteria.
        Message::SelectAllLinks => {
            if state.selection_mode {
                let indices_to_select: Vec<usize> = state
                    .links
                    .iter()
                    .enumerate()
                    .filter_map(|(i, link)| {
                        let should_include = if state.selected_catalog_id == ALL_CATALOG_ID {
                            true
                        } else if state.selected_catalog_id == UNCATEGORIZED_ID {
                            link.catalog_id == UNCATEGORIZED_ID
                                || !state.catalogs.iter().any(|c| c.id == link.catalog_id)
                        } else {
                            link.catalog_id == state.selected_catalog_id
                        };

                        if should_include { Some(i) } else { None }
                    })
                    .collect();

                for index in indices_to_select {
                    state.selected_links.insert(index);
                }
            }
        }
        // Clears the current link selection.
        Message::DeselectAllLinks => {
            state.selected_links.clear();
        }
        // Updates the destination catalog during a multi-link move operation.
        Message::MoveLinksCatalogChanged(catalog_id) => {
            state.move_links_catalog_id = catalog_id;
        }
        // Executes the moving of multiple links to a target catalog.
        Message::ConfirmMoveLinks => {
            if !state.move_links_catalog_id.is_empty() {
                println!(
                    "[DEBUG UPDATE] Moving {} selected links to catalog ID: {}",
                    state.selected_links.len(),
                    state.move_links_catalog_id
                );
                for &index in &state.selected_links {
                    if let Some(link) = state.links.get_mut(index) {
                        link.catalog_id = state.move_links_catalog_id.clone();
                    }
                }

                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error to save config: {}", e);
                }

                if state.selected_catalog_id == UNCATEGORIZED_ID && !state.has_uncategorized_links()
                {
                    state.selected_catalog_id = ALL_CATALOG_ID.to_string();
                }

                state.selected_links.clear();
                state.selection_mode = false;
                state.selection_mode_type = SelectionModeType::None;
            }
            state.show_move_links_modal = false;
        }
        // Executes the deletion of multiple selected links.
        Message::DeleteSelectedLinks => {
            println!(
                "[DEBUG UPDATE] Deleting {} selected links",
                state.selected_links.len()
            );
            state.show_delete_selected_modal = false;

            let mut indices: Vec<usize> = state.selected_links.iter().copied().collect();
            indices.sort_by(|a, b| b.cmp(a));

            for &index in &indices {
                if index < state.links.len() {
                    let link_title = state.links[index].title.clone();
                    let is_shortcut = state.links[index].is_shortcut;

                    if is_shortcut {
                        if let Err(e) = DesktopShortcuts::remove_shortcut(&link_title) {
                            eprintln!("[WARNING UPDATE] Failed to remove desktop shortcut: {}", e);
                        }
                    }

                    state.remove_link_icon(&link_title);
                    state.links.remove(index);
                }
            }

            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error to save config: {}", e);
            }

            if state.selected_catalog_id == UNCATEGORIZED_ID && !state.has_uncategorized_links() {
                state.selected_catalog_id = ALL_CATALOG_ID.to_string();
            }

            state.selected_links.clear();
            state.selection_mode = false;
            state.selection_mode_type = SelectionModeType::None;
        }
        // Activates the selection mode specifically for moving items.
        Message::ActivateMoveMode => {
            state.show_multi_selection_menu = false;
            state.selection_mode = true;
            state.selection_mode_type = SelectionModeType::Move;
            state.selected_links.clear();
        }
        // Activates the selection mode specifically for deleting items.
        Message::ActivateDeleteMode => {
            state.show_multi_selection_menu = false;
            state.selection_mode = true;
            state.selection_mode_type = SelectionModeType::Delete;
            state.selected_links.clear();
        }
        // Validates the current selection before showing the move confirmation.
        Message::ConfirmMove => {
            if !state.selected_links.is_empty() {
                state.show_move_links_modal = true;
                state.move_links_catalog_id = state
                    .catalogs
                    .first()
                    .map(|c| c.id.clone())
                    .unwrap_or_default();
            }
        }
        // Validates the current selection before showing the mass-deletion modal.
        Message::ConfirmDelete => {
            if !state.selected_links.is_empty() {
                state.show_delete_selected_modal = true;
            }
        }
        // Handles low-level keyboard input for UI navigation (e.g., Tab focus).
        Message::KeyboardEvent(keyboard_event) => {
            match keyboard_event {
                keyboard::Event::KeyPressed { key, modifiers, .. } => {
                    if let keyboard::Key::Named(Named::Tab) = key {
                        return if modifiers.shift() {
                            focus_previous()
                        } else {
                            focus_next()
                        };
                    }
                }
                _ => {}
            }
            return Task::none();
        }
        // Updates the underlying executable command for a specific browser.
        Message::CustomCommandChanged(browser_id, command) => {
            state.custom_commands.set_command(&browser_id, command);
            if let Err(e) = state.custom_commands.save() {
                eprintln!("[WARNING UPDATE] Error saving custom commands: {}", e);
            }
        }
        // Initiates a synchronization event for the specified rclone remote.
        Message::TriggerSync => {
            if !state.remote_name.is_empty() {
                state.sync_manager.trigger_sync(state.remote_name.clone());
            }
        }
        // Increments the sync rotation angle for the UI spinner.
        Message::UpdateSyncRotation => {
            state.sync_manager.update_rotation(5.0);
        }
        // Updates the preferred rclone remote name.
        Message::RemoteNameChanged(remote) => {
            println!("[DEBUG UPDATE] RemoteNameChanged: {}", remote);
            state.remote_name = remote;

            return update(state, Message::CheckRecoveryStatus);
        }
        // Toggles whether synchronization must be triggered manually by the user.
        Message::ManualSyncChanged(enabled) => {
            println!("[DEBUG UPDATE] Manual sync changed to: {}", enabled);
            state.manual_sync = enabled;
            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error saving config: {}", e);
            }
        }
        // Checks for rclone installation and retrieves available remotes asynchronously.
        Message::CheckRcloneStatus => {
            return Task::perform(
                async {
                    if !RcloneManager::is_installed() {
                        return Err("Rclone Not Available".to_string());
                    }

                    match RcloneManager::list_remotes() {
                        Ok(remotes) => Ok(remotes),
                        Err(e) => Err(format!("Error listing remotes: {}", e)),
                    }
                },
                |result| Message::RcloneStatusChecked(result),
            );
        }
        // Updates the UI state with the results of the rclone system check.
        Message::RcloneStatusChecked(result) => match result {
            Ok(remotes) => {
                state.available_remotes = remotes;
                state.rclone_status = Some(Ok(()));
            }
            Err(e) => {
                state.rclone_status = Some(Err(e));
                state.available_remotes.clear();
            }
        },
        // Checks for the synchronization state of the local data compared to the remote.
        Message::CheckRecoveryStatus => {
            let remote_name = state.remote_name.clone();

            println!("[DEBUG UPDATE] Spawning async task for recovery check...");
            return Task::perform(
                async move {
                    println!("[DEBUG ASYNC] Recovery check starting for: {}", remote_name);
                    let mut recovery = crate::recovery_manager::RecoveryManager::new();

                    let result = recovery.check_status(&remote_name);
                    println!("[DEBUG ASYNC] check_status returned: {:?}", result);

                    match result {
                        Ok(crate::recovery_manager::RecoveryStatus::InSync) => {
                            Message::RecoveryStatusChecked(false)
                        }
                        Ok(crate::recovery_manager::RecoveryStatus::KeyMismatch {
                            local,
                            remote,
                        }) => {
                            println!("[DEBUG ASYNC] Status: KeyMismatch");
                            println!("[DEBUG ASYNC] Local: {}", local);
                            println!("[DEBUG ASYNC] Remote: {}", remote);
                            Message::RecoveryStatusChecked(true)
                        }
                        Ok(_) => {
                            println!("[DEBUG ASYNC] Status: Other (needs recovery)");
                            Message::RecoveryStatusChecked(true)
                        }
                        Err(e) => {
                            eprintln!("[WARNING ASYNC] Status: Error - {}", e);
                            Message::RecoveryStatusChecked(false)
                        }
                    }
                },
                |msg| msg,
            );
        }
        // Updates the state to show the recovery modal if a mismatch is detected.
        Message::RecoveryStatusChecked(needs_recovery) => {
            state.show_recovery_modal = needs_recovery;

            if !needs_recovery {
                if let Err(e) = state.save_to_config() {
                    eprintln!("[WARNING UPDATE] Error saving config: {}", e);
                }
            }
        }
        // Starts the recovery process by backing up local data before pulling from remote.
        Message::TriggerRecovery => {
            state.show_recovery_modal = false;
            let remote_name = state.remote_name.clone();

            return Task::perform(
                async move {
                    // We use thread::spawn for blocking I/O operations.
                    let result = thread::spawn(move || {
                        let rclone_manager = RcloneManager::new(&remote_name);
                        rclone_manager.backup_local_before_pull()
                    })
                    .join()
                    .unwrap_or_else(|_| Err("Backup thread failed".to_string()));

                    Message::BackupCompleted(result)
                },
                |msg| msg,
            );
        }

        // Handler for a completed backup operation.
        Message::BackupCompleted(result) => {
            if let Err(e) = result {
                eprintln!("[WARNING STATE] Backup failed: {}", e);
            }

            let remote_name = state.remote_name.clone();
            let sync_manager = state.sync_manager.clone();

            // Create an oneshot channel (one sender, one receiver)
            let (tx, rx) = futures::channel::oneshot::channel::<()>();

            return Task::perform(
                async move {
                    println!("[DEBUG UPDATE] Starting recovery and waiting for signal...");

                    // Trigger the synchronization thread
                    thread::spawn(move || {
                        sync_manager.trigger_recovery(remote_name);

                        // Wait for status to become Synced or Error in the separate thread
                        loop {
                            let status = sync_manager.get_state().status;
                            match status {
                                SyncStatus::Synced | SyncStatus::Error(_) => break,
                                _ => thread::sleep(std::time::Duration::from_millis(50)),
                            }
                        }

                        // Notify the channel that rclone has finished
                        let _ = tx.send(());
                    });

                    // The 'await' here does NOT consume CPU. The task "sleeps"
                    // until tx.send(()) is called in the other thread.
                    let _ = rx.await;

                    Message::RecoveryFinished
                },
                |msg| msg,
            );
        }
        // Finalizes the recovery process and reloads data from disk.
        Message::RecoveryFinished => {
            state.reload_from_disk();

            // Reset UI selections to avoid index errors
            state.selected_catalog_id = ALL_CATALOG_ID.to_string();
            state.selected_links.clear();

            println!("[DEBUG UPDATE] Interface successfully updated after recovery.");

            return Task::done(Message::UpdateWindow);
        }
        // Updates the index of the link row currently hovered by the user.
        Message::LinkHovered(maybe_index) => {
            state.hovered_link_index = maybe_index;
        }
        // Inverts the favorite status of a link and persists the change to the configuration file.
        Message::ToggleFavorite(index) => {
            if let Some(link) = state.links.get_mut(index) {
                let was_favorite = link.is_favorite;
                link.is_favorite = !link.is_favorite;
                println!("[DEBUG UPDATE] Toggled favorite for: {}", link.title);

                if state.selected_catalog_id == FAVORITES_ID && was_favorite {
                    if !state.has_favorite_links() {
                        state.selected_catalog_id = ALL_CATALOG_ID.to_string();
                        println!("[DEBUG UPDATE] Switched to All catalog (no more favorites)");
                    }
                }
            }

            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error saving config: {}", e);
            }
        }
        // Toggles WebApp mode for a link and saves the updated preference to disk.
        Message::OpenAsWebapp(index) => {
            if let Some(link) = state.links.get_mut(index) {
                link.is_webapp = !link.is_webapp;
                println!(
                    "[DEBUG UPDATE] Toggled WebApp mode for '{}': {} -> {}",
                    link.title, !link.is_webapp, link.is_webapp
                );

                if link.is_shortcut {
                    println!("[DEBUG UPDATE] Updating desktop shortcut with new WebApp state");

                    let command_path = state
                        .custom_commands
                        .get_command(state.default_browser.as_str())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.as_str());

                    if let Err(e) = DesktopShortcuts::update_shortcut(
                        &link.title,
                        &link.title,
                        &link.url,
                        &state.default_browser,
                        link.is_webapp,
                        command_path,
                    ) {
                        eprintln!("[WARNING UPDATE] Failed to update desktop shortcut: {}", e);
                    } else {
                        println!("[DEBUG UPDATE] Desktop shortcut updated successfully");
                    }
                }
            }

            if let Err(e) = state.save_to_config() {
                eprintln!("[WARNING UPDATE] Error saving config: {}", e);
            }
        }
        // Manages individual action button hover states with a guard to prevent flickering.
        Message::ActionButtonHovered(maybe_index) => {
            if maybe_index.is_none() && state.hovered_action_button.is_some() {
                return Task::none();
            }
            state.hovered_action_button = maybe_index;
        }
        // Explicitly clears the action button hover state, usually triggered on container exit.
        Message::OnlyButtonHoveredNone => {
            state.hovered_action_button = None;
        }
        // Fallback message to trigger a layout re-render without state changes.
        Message::UpdateWindow => return Task::none(),
    }
    Task::none()
}
