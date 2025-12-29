//! Core application logic and lifecycle management.
//!
//! This module defines the [`WebSynap`] structure, which serves as the main entry
//! point for the Iced framework's runtime, handling state initialization,
//! message processing, and view rendering.

use crate::messages::Message;
use crate::state::AppState;
use crate::update;
use crate::view;
use iced::window::frames;
use iced::{Element, Event, Size, Subscription, Task, event, window};

/// The central structure representing the state and logic of the WebSynap application.
///
/// It acts as the orchestrator between the internal [`AppState`], the update logic,
/// and the user interface composition.
pub struct WebSynap {
    /// The internal state of the application, containing catalogs, links, and UI status.
    state: AppState,
}

impl WebSynap {
    /// Creates a new instance of the WebSynap application, initializing the state.
    ///
    /// # Returns
    ///
    /// A new instance of [`Self`] with the state loaded from persistent storage
    /// or initialized with defaults.
    pub fn new() -> Self {
        Self {
            state: AppState::new(),
        }
    }

    /// Processes application messages and updates the internal state.
    ///
    /// This method is called by the Iced framework whenever an interaction or event
    /// dispatches a [`Message`].
    ///
    /// # Parameters
    ///
    /// * `message`: The [`Message`] to be processed.
    ///
    /// # Returns
    ///
    /// A [`Task<Message>`] representing any asynchronous operations or side effects
    /// triggered by the update.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Special case: Intercept settings request to trigger an immediate Rclone status check
        if matches!(message, Message::ShowSettings) {
            self.state.show_settings_modal = true;
            return Task::batch(vec![update::update(
                &mut self.state,
                Message::CheckRcloneStatus,
            )]);
        }

        // Delegate all other messages to the dedicated update module
        update::update(&mut self.state, message)
    }

    /// Renders the user interface based on the current application state.
    ///
    /// # Returns
    ///
    /// An [`Element<Message>`] representing the root of the visual widget tree.
    pub fn view(&self) -> Element<Message> {
        view::view(&self.state)
    }

    /// Manages active subscriptions for system events and background processes.
    ///
    /// This includes listening for window resizing, keyboard input, and
    /// frame-based animations for the sync icon.
    ///
    /// # Returns
    ///
    /// A [`Subscription<Message>`] that dispatches messages based on external events.
    pub fn subscription(&self) -> Subscription<Message> {
        let sync_state = self.state.sync_manager.get_state();

        // Standard event listeners for UI responsiveness
        let mut subscriptions = vec![
            event::listen().map(Message::EventOccurred),
            event::listen().map(|event| {
                if let Event::Keyboard(key_event) = event {
                    Message::KeyboardEvent(key_event)
                } else if let Event::Window(window::Event::Resized(size)) = event {
                    // Update the state with new window dimensions for menu positioning
                    Message::WindowResized(Size::new(size.width, size.height))
                } else {
                    Message::UpdateWindow
                }
            }),
        ];

        // Enable frame-rate-based rotation animation only during active synchronization
        if sync_state.is_syncing {
            subscriptions.push(frames().map(|_| Message::UpdateSyncRotation));
        }

        Subscription::batch(subscriptions)
    }
}

impl Default for WebSynap {
    /// Provides a default constructor for the application.
    ///
    /// # Returns
    ///
    /// A new instance of [`WebSynap`] via the `new` method.
    fn default() -> Self {
        Self::new()
    }
}
