//! Manages the recovery and synchronization verification system.
//!
//! This module handles the creation, verification, and comparison of recovery keys
//! to detect when local configuration differs from cloud backup, triggering
//! automatic or manual restoration prompts.

use crate::config::Config;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use uuid::Uuid;

/// The filename used for storing the synchronization key both locally and remotely.
const RECOVERY_FILE: &str = "WebSynap-Recovery";

/// Represents the current recovery/synchronization status.
#[derive(Debug, Clone, PartialEq)]
pub enum RecoveryStatus {
    /// Local and remote keys match - everything is synchronized.
    InSync,
    /// Keys don't match - restoration or backup update may be needed.
    KeyMismatch {
        /// The UUID string found in the local configuration.
        local: String,
        /// The UUID string found on the cloud remote.
        remote: String,
    },
    /// No local key exists yet (typical for fresh installations).
    NoLocalKey,
    /// No remote key exists yet (initializes during the first cloud sync).
    NoRemoteKey,
}

/// Represents the recovery key state and provides methods for verification.
pub struct RecoveryManager {
    /// Absolute path to the local recovery file.
    local_recovery_path: PathBuf,
    /// The current local recovery key loaded in memory.
    local_key: Option<String>,
}

impl RecoveryManager {
    /// Creates a new `RecoveryManager` instance.
    ///
    /// # Behavior
    ///
    /// Resolves the base configuration directory and appends the recovery filename.
    ///
    /// # Returns
    ///
    /// A new instance of [`RecoveryManager`].
    pub fn new() -> Self {
        let config_dir = Config::get_base_config_dir();
        let local_recovery_path = config_dir.join(RECOVERY_FILE);

        Self {
            local_recovery_path,
            local_key: None,
        }
    }

    /// Ensures a recovery key exists locally, creating one if necessary.
    ///
    /// # Behavior
    ///
    /// If the file exists, it reads and trims the content. If not, it triggers
    /// [`RecoveryManager::create_new_key`].
    ///
    /// # Returns
    ///
    /// `Ok(String)` containing the local key, or `Err` if the file is inaccessible.
    pub fn ensure_local_key(&mut self) -> Result<String, String> {
        if self.local_recovery_path.exists() {
            match fs::read_to_string(&self.local_recovery_path) {
                Ok(key) => {
                    let trimmed = key.trim().to_string();
                    self.local_key = Some(trimmed.clone());
                    Ok(trimmed)
                }
                Err(e) => Err(format!("Failed to read recovery file: {}", e)),
            }
        } else {
            self.create_new_key()
        }
    }

    /// Creates a new recovery key and saves it to the local disk.
    ///
    /// # Behavior
    ///
    /// Generates a random UUID v4 and persists it to the recovery path.
    ///
    /// # Returns
    ///
    /// `Ok(String)` containing the new key, or `Err` if the write operation fails.
    fn create_new_key(&mut self) -> Result<String, String> {
        let new_key = Uuid::new_v4().to_string();

        fs::write(&self.local_recovery_path, &new_key)
            .map_err(|e| format!("Failed to write recovery key: {}", e))?;

        self.local_key = Some(new_key.clone());
        Ok(new_key)
    }

    /// Reads the remote recovery key from the cloud via rclone.
    ///
    /// # Parameters
    ///
    /// * `remote_name`: The identifier of the rclone remote to query.
    ///
    /// # Behavior
    ///
    /// Execute `rclone cat` on the remote recovery path. It distinguishes between
    /// a missing file (which is a valid state) and a network/configuration error.
    ///
    /// # Returns
    ///
    /// `Ok(Some(String))` if the remote key exists, `Ok(None)` if not found,
    /// or `Err(String)` if the rclone command fails.
    pub fn get_remote_key(&self, remote_name: &str) -> Result<Option<String>, String> {
        let remote_path = format!("{}:WebSynap/{}", remote_name, RECOVERY_FILE);

        // Try to read the remote recovery file
        let output = Command::new("rclone")
            .arg("cat")
            .arg(&remote_path)
            .output()
            .map_err(|e| format!("Failed to execute rclone: {}", e))?;

        if output.status.success() {
            let key = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if key.is_empty() {
                Ok(None)
            } else {
                Ok(Some(key))
            }
        } else {
            // File doesn't exist remotely or other error
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("not found") || stderr.contains("doesn't exist") {
                Ok(None)
            } else {
                Err(format!("Failed to read remote key: {}", stderr))
            }
        }
    }

    /// Compares local and remote keys to determine synchronization status.
    ///
    /// # Parameters
    ///
    /// * `remote_name`: The name of the rclone remote to compare against.
    ///
    /// # Behavior
    ///
    /// Fetches both local and remote keys. If they differ, it signals a mismatch
    /// allowing the application logic to decide whether to pull or push data.
    ///
    /// # Returns
    ///
    /// `Ok(RecoveryStatus)` indicating the current state, or `Err` on network failure.
    pub fn check_status(&mut self, remote_name: &str) -> Result<RecoveryStatus, String> {
        let local_key = self.ensure_local_key().ok();
        let remote_key = self.get_remote_key(remote_name)?;

        match (local_key, remote_key) {
            (Some(l), Some(r)) => {
                if l == r {
                    Ok(RecoveryStatus::InSync)
                } else {
                    // Signal the mismatch so update.rs can take action
                    Ok(RecoveryStatus::KeyMismatch {
                        local: l,
                        remote: r,
                    })
                }
            }
            (None, Some(r)) => Ok(RecoveryStatus::KeyMismatch {
                local: "".into(),
                remote: r,
            }),
            (Some(_), None) => Ok(RecoveryStatus::NoRemoteKey),
            (None, None) => Ok(RecoveryStatus::NoLocalKey),
        }
    }

    /// Overwrites the local recovery key, typically after a successful pull operation.
    ///
    /// # Parameters
    ///
    /// * `new_key`: The UUID key downloaded from the remote.
    ///
    /// # Behavior
    ///
    /// Updates both the in-memory state and the file on disk to align with the cloud.
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, or `Err` if the file cannot be written.
    pub fn update_local_key(&mut self, new_key: String) -> Result<(), String> {
        fs::write(&self.local_recovery_path, &new_key)
            .map_err(|e| format!("Failed to update recovery key: {}", e))?;

        self.local_key = Some(new_key);
        Ok(())
    }
}

impl Default for RecoveryManager {
    /// Provides the default constructor for [`RecoveryManager`].
    fn default() -> Self {
        Self::new()
    }
}
