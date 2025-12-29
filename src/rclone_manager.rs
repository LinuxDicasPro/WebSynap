//! This module provides a wrapper around the `rclone` CLI tool.
//!
//! It handles local-to-remote synchronization, remote-to-local synchronization,
//! and environment checks to ensure the cloud backup of application data.

use std::env;
use std::path::PathBuf;
use std::process::Command;

/// Represents the high-level synchronization state.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncStatus {
    /// No synchronization activity.
    Idle,
    /// An rclone process is currently running.
    Syncing,
    /// Local and remote data are successfully aligned.
    Synced,
    /// An operation failed, containing the error message.
    Error(String),
}

/// Manages the execution of rclone commands for the application's config directory.
pub struct RcloneManager {
    /// The name of the configured rclone remote (e.g., "gdrive").
    remote_name: String,
    /// The absolute path to the local application data.
    local_path: String,
}

impl RcloneManager {
    /// Creates a new `RcloneManager` instance.
    ///
    /// # Parameters
    ///
    /// * `remote_name`: The identifier of the remote configured in rclone.
    ///
    /// # Behavior
    ///
    /// It automatically resolves the application's configuration path by
    /// checking the `HOME` or `USERPROFILE` environment variables.
    ///
    /// # Returns
    ///
    /// A new instance of [`RcloneManager`].
    pub fn new(remote_name: &str) -> Self {
        let home = env::var("HOME")
            .or_else(|_| env::var("USERPROFILE"))
            .expect("Could not find HOME directory");
        let local = format!("{}/.config/websynap", home);

        Self {
            remote_name: remote_name.to_string(),
            local_path: local,
        }
    }

    /// Creates a local backup before pulling from remote.
    ///
    /// # Returns
    ///
    /// `Ok(PathBuf)` with the backup location, or `Err(String)` on failure.
    pub fn backup_local_before_pull(&self) -> Result<PathBuf, String> {
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let backup_dir = PathBuf::from(&self.local_path)
            .parent()
            .ok_or("Invalid config path")?
            .join(format!("websynap_backup_{}", timestamp));

        let output = Command::new("cp")
            .arg("-r")
            .arg(&self.local_path)
            .arg(&backup_dir)
            .output()
            .map_err(|e| format!("Failed to create backup: {}", e))?;

        if output.status.success() {
            Ok(backup_dir)
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    /// Pulls data from the cloud remote to the local machine.
    ///
    /// # Behavior
    ///
    /// Syncs the `WebSynap` folder from the remote to the local configuration directory.
    /// Empty source directories are created to maintain structure.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the rclone command exits successfully, or `Err(String)` with the stderr output.
    pub fn pull(&self) -> Result<(), String> {
        let remote = format!("{}:WebSynap", self.remote_name);
        println!(
            "[DEBUG RCLONE_MANAGER] Recovery {} to {}",
            remote, self.local_path
        );

        let output = Command::new("rclone")
            .arg("sync")
            .arg(&remote)
            .arg(&self.local_path)
            .arg("--create-empty-src-dirs")
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            println!("[DEBUG RCLONE_MANAGER] Recovery finished successfully");
            Ok(())
        } else {
            let error_msg = String::from_utf8_lossy(&output.stderr).to_string();
            eprintln!("[WARNING RCLONE_MANAGER] {}", error_msg);
            Err(error_msg)
        }
    }

    /// Pushes local data to the cloud remote.
    ///
    /// # Behavior
    ///
    /// Performs a one-way sync from the local configuration directory to the `WebSynap`
    /// folder on the remote. This effectively backs up the local database and settings.
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, or `Err(String)` containing the process error output.
    pub fn push(&self) -> Result<(), String> {
        let remote = format!("{}:WebSynap", self.remote_name);
        println!(
            "[DEBUG RCLONE_MANAGER] Syncing {} to {}",
            self.local_path, remote
        );

        let output = Command::new("rclone")
            .arg("sync")
            .arg(&self.local_path)
            .arg(&remote)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            println!("[DEBUG RCLONE_MANAGER] Sync finished successfully");
            Ok(())
        } else {
            let error_msg = String::from_utf8_lossy(&output.stderr).to_string();
            eprintln!("[WARNING RCLONE_MANAGER] {}", error_msg);
            Err(error_msg)
        }
    }

    /// Checks if the local directory and the remote folder are identical.
    ///
    /// # Behavior
    ///
    /// Use `rclone check --one-way` to verify if the remote has all the files
    /// currently present on the local machine without performing any changes.
    ///
    /// # Returns
    ///
    /// `true` if the contents are identical; `false` if they differ or if the command fails.
    pub fn is_synced(&self) -> bool {
        let remote = format!("{}:WebSynap", self.remote_name);

        let status = Command::new("rclone")
            .arg("check")
            .arg(&self.local_path)
            .arg(&remote)
            .arg("--one-way")
            .status();

        match status {
            Ok(s) => s.success(),
            Err(_) => false,
        }
    }

    /// Verifies if the `rclone` executable is available in the system's PATH.
    ///
    /// # Returns
    ///
    /// `true` if rclone is installed and accessible; `false` otherwise.
    pub fn is_installed() -> bool {
        Command::new("rclone").arg("version").output().is_ok()
    }

    /// Lists all remotes configured in the user's rclone configuration.
    ///
    /// # Behavior
    ///
    /// Parses the output of `rclone listremotes` and strips the trailing colons.
    ///
    /// # Returns
    ///
    /// A `Result` containing a `Vec<String>` of remote names or an error message.
    pub fn list_remotes() -> Result<Vec<String>, String> {
        let output = Command::new("rclone")
            .arg("listremotes")
            .output()
            .map_err(|e| e.to_string())?;

        if !output.status.success() {
            return Err("Failed to list remotes".to_string());
        }

        let remotes_str = String::from_utf8_lossy(&output.stdout);
        let remotes: Vec<String> = remotes_str
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.ends_with(':') {
                    Some(trimmed.trim_end_matches(':').to_string())
                } else {
                    None
                }
            })
            .collect();

        Ok(remotes)
    }
}
