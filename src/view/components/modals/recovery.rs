//! Recovery modal component for cloud restoration.
//!
//! This module provides the user interface for restoring configuration
//! from cloud backup when a key mismatch is detected.

use crate::messages::Message;
use crate::state::AppState;
use crate::view::components::modals::generic_confirm_dialog;
use iced::Element;

/// Creates the recovery confirmation modal.
///
/// This modal is shown when the local and remote recovery keys don't match,
/// indicating that cloud data may be newer than local data.
///
/// # Parameters
///
/// * `state`: A reference to the current application state.
///
/// # Returns
///
/// An `iced::Element` representing the recovery modal.
pub fn recovery_modal(_state: &AppState) -> Element<Message> {
    let message = "A different configuration was detected in your cloud backup.".to_string();

    let second_message = Some(
        "This usually happens after reinstalling the system or switching devices. \
         Restoring will replace your current local configuration with the cloud version. \
         Your current local data will be backed up before restoration."
            .to_string(),
    );

    generic_confirm_dialog(
        "Restore Configuration from Cloud?",
        message,
        second_message,
        "Restore from Cloud",
        "Keep Local Version",
        Message::TriggerRecovery,
        Message::CloseMenus,
    )
}
