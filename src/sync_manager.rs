//! This module manages the background synchronization logic using `rclone`.
//!
//! It handles thread spawning, state tracking (such as rotation for UI spinners),
//! and ensures that multiple sync requests are handled gracefully through a
//! pending-sync mechanism.

use crate::rclone_manager::{RcloneManager, SyncStatus};
use crate::recovery_manager::RecoveryManager;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Represents the current visual and logical state of the synchronization process.
#[derive(Debug, Clone)]
pub struct SyncState {
    /// The high-level status of the sync (Idle, Syncing, Synced, or Error).
    pub status: SyncStatus,
    /// The current rotation angle (0-359) for UI animation purposes.
    pub rotation: f32,
    /// The timestamp of the last successful synchronization.
    pub last_sync: Option<Instant>,
    /// Whether a background sync thread is currently active.
    pub is_syncing: bool,
}

impl Default for SyncState {
    /// Returns a default `SyncState` in an `Idle` status.
    fn default() -> Self {
        Self {
            status: SyncStatus::Idle,
            rotation: 0.0,
            is_syncing: false,
            last_sync: None,
        }
    }
}

/// Orchestrates background threads to perform `rclone` operations without blocking the UI.
pub struct SyncManager {
    /// Thread-safe access to the shared [`SyncState`].
    state: Arc<Mutex<SyncState>>,
    /// Handle to the currently running worker thread, if any.
    sync_handle: Arc<Mutex<Option<thread::JoinHandle<()>>>>,
    /// Atomic-like flag to indicate if a new sync should start immediately after the current one finishes.
    pending_sync: Arc<Mutex<bool>>,
}

impl SyncManager {
    /// Creates a new `SyncManager` with default idle states.
    ///
    /// # Returns
    ///
    /// A new instance of [`SyncManager`].
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(SyncState::default())),
            sync_handle: Arc::new(Mutex::new(None)),
            pending_sync: Arc::new(Mutex::new(false)),
        }
    }

    /// Retrieves a snapshot of the current synchronization state.
    ///
    /// # Returns
    ///
    /// A cloned instance of [`SyncState`].
    pub fn get_state(&self) -> SyncState {
        self.state.lock().unwrap().clone()
    }

    /// Updates the rotation angle for the UI sync spinner.
    ///
    /// # Parameters
    ///
    /// * `delta`: The number of degrees to add to the current rotation.
    ///
    /// # Behavior
    ///
    /// Only updates the rotation if `is_syncing` is true. The value is kept within
    /// the range of `[0.0, 360.0)`.
    pub fn update_rotation(&self, delta: f32) {
        if let Ok(mut state) = self.state.lock() {
            if state.is_syncing {
                state.rotation = (state.rotation + delta) % 360.0;
            }
        }
    }

    /// Triggers a recovery operation in a background thread.
    ///
    /// # Parameters
    ///
    /// * `remote_name`: The name of the rclone remote to pull data from.
    ///
    /// # Behavior
    ///
    /// This is a non-blocking operation. It performs a "pull" from the cloud to overwrite
    /// local data. Upon success, it updates the local recovery key to match the remote key.
    /// If a sync is already in progress, the recovery request is ignored.
    pub fn trigger_recovery(&self, remote_name: String) {
        // Prevent multiple concurrent recovery or sync operations
        if self.is_syncing() {
            return;
        }

        let state_arc = Arc::clone(&self.state);
        let sync_handle = Arc::clone(&self.sync_handle);

        let handle = thread::spawn(move || {
            let manager = RcloneManager::new(&remote_name);
            let mut recovery = RecoveryManager::new();

            // Set state to syncing
            {
                let mut s = state_arc.lock().unwrap();
                s.is_syncing = true;
                s.status = SyncStatus::Syncing;
            }

            let result = manager.pull();

            // Process results and update shared state
            {
                let mut s = state_arc.lock().unwrap();
                match result {
                    Ok(_) => {
                        // After pulling data, ensure the local recovery key is updated
                        if let Ok(Some(remote_key)) = recovery.get_remote_key(&remote_name) {
                            if let Err(e) = recovery.update_local_key(remote_key) {
                                eprintln!("[WARNING SYNC_MANAGER] Failed to update recovery key after pull: {}", e);
                            }
                        }

                        s.status = SyncStatus::Synced;
                        s.last_sync = Some(Instant::now());
                    }
                    Err(e) => {
                        s.status = SyncStatus::Error(format!("Recovery failed: {}", e));
                    }
                }
                s.is_syncing = false;
                s.rotation = 0.0;
            }

            *sync_handle.lock().unwrap() = None;
        });

        *self.sync_handle.lock().unwrap() = Some(handle);
    }

    /// Triggers a standard synchronization (push) operation.
    ///
    /// # Parameters
    ///
    /// * `remote_name`: The name of the rclone remote to sync with.
    ///
    /// # Behavior
    ///
    /// If a sync is already in progress, it sets a `pending_sync` flag to true,
    /// ensuring another sync cycle runs once the current one completes.
    /// If no sync is active, it spawns a new worker thread via [`SyncManager::start_sync_thread`].
    pub fn trigger_sync(&self, remote_name: String) {
        if self.is_syncing() {
            *self.pending_sync.lock().unwrap() = true;
            return;
        }

        *self.pending_sync.lock().unwrap() = true;

        self.start_sync_thread(remote_name);
    }

    /// Spawns the background worker thread for rclone push operations.
    ///
    /// # Parameters
    ///
    /// * `remote_name`: The rclone remote target.
    ///
    /// # Behavior
    ///
    /// The thread loops as long as `pending_sync` is true. In each iteration,
    /// it checks if the local state matches the remote via [`RcloneManager::is_synced`].
    /// If they are not in sync, it performs a push.
    fn start_sync_thread(&self, remote_name: String) {
        let state = Arc::clone(&self.state);
        let sync_handle = Arc::clone(&self.sync_handle);
        let pending_sync = Arc::clone(&self.pending_sync);

        let handle = thread::spawn(move || {
            loop {
                // Reset the pending flag at the start of the loop
                *pending_sync.lock().unwrap() = false;

                {
                    let mut s = state.lock().unwrap();
                    s.status = SyncStatus::Syncing;
                    s.is_syncing = true;
                }

                let manager = RcloneManager::new(&remote_name);

                if manager.is_synced() {
                    let mut s = state.lock().unwrap();
                    s.status = SyncStatus::Synced;
                    s.last_sync = Some(Instant::now());
                    s.is_syncing = false;
                    s.rotation = 0.0;
                } else {
                    let result = manager.push();

                    {
                        let mut s = state.lock().unwrap();
                        match result {
                            Ok(_) => {
                                s.status = SyncStatus::Synced;
                                s.last_sync = Some(Instant::now());
                            }
                            Err(e) => {
                                s.status = SyncStatus::Error(e);
                            }
                        }
                        s.is_syncing = false;
                        s.rotation = 0.0;
                    }
                }

                // Short delay to prevent rapid-fire thread loops
                thread::sleep(Duration::from_millis(500));

                let has_pending = *pending_sync.lock().unwrap();
                if !has_pending {
                    break;
                }
            }

            *sync_handle.lock().unwrap() = None;
        });

        *self.sync_handle.lock().unwrap() = Some(handle);
    }

    /// Checks if a sync thread is currently active.
    ///
    /// # Returns
    ///
    /// `true` if syncing is in progress, `false` otherwise.
    pub fn is_syncing(&self) -> bool {
        self.state.lock().unwrap().is_syncing
    }
}

impl Default for SyncManager {
    /// Provides the default constructor for [`SyncManager`].
    fn default() -> Self {
        Self::new()
    }
}
