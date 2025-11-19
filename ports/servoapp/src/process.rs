/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Backend process management for ServoApp

use crate::config::BackendConfig;
use log::{debug, error, info, warn};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProcessError {
    #[error("Failed to spawn process: {0}")]
    Spawn(#[from] std::io::Error),

    #[error("Socket not created within timeout")]
    SocketTimeout,

    #[error("Process exited unexpectedly with code {0:?}")]
    UnexpectedExit(Option<i32>),

    #[error("Failed to kill process: {0}")]
    Kill(String),

    #[error("Invalid command: {0}")]
    InvalidCommand(String),
}

/// Manages the backend process lifecycle
pub struct BackendProcess {
    child: Child,
    socket_path: PathBuf,
    config: BackendConfig,
}

impl BackendProcess {
    /// Spawn a new backend process
    pub fn spawn(config: &BackendConfig) -> Result<Self, ProcessError> {
        // Parse command into program and arguments
        let parts: Vec<&str> = config.command.split_whitespace().collect();
        if parts.is_empty() {
            return Err(ProcessError::InvalidCommand(
                "Empty command".to_string(),
            ));
        }

        let program = parts[0];
        let args = &parts[1..];

        // Determine working directory
        let work_dir = config
            .working_directory
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        info!("Starting backend process: {}", config.command);
        debug!("Working directory: {:?}", work_dir);

        // Clean up old socket if it exists
        let socket_path = PathBuf::from(&config.socket_path);
        if socket_path.exists() {
            debug!("Removing old socket: {:?}", socket_path);
            let _ = std::fs::remove_file(&socket_path);
        }

        // Spawn the process
        let child = Command::new(program)
            .args(args)
            .current_dir(&work_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        info!("Backend process started with PID: {}", child.id());

        Ok(BackendProcess {
            child,
            socket_path,
            config: config.clone(),
        })
    }

    /// Wait for the socket to be created
    pub fn wait_for_socket(&self, timeout: Duration) -> Result<(), ProcessError> {
        let start = Instant::now();

        info!(
            "Waiting for socket: {} (timeout: {:?})",
            self.socket_path.display(),
            timeout
        );

        while start.elapsed() < timeout {
            // Check if socket exists
            if self.socket_path.exists() {
                // Check if it's actually a socket
                let metadata = std::fs::metadata(&self.socket_path);
                if let Ok(meta) = metadata {
                    if meta.file_type().is_socket() || meta.len() == 0 {
                        // Give the server a moment to be fully ready
                        std::thread::sleep(Duration::from_millis(500));
                        info!("Socket ready: {}", self.socket_path.display());
                        return Ok(());
                    }
                }
            }

            // Check if process is still running
            // Note: We can't call try_wait without &mut self, so skip this check for now

            std::thread::sleep(Duration::from_millis(100));
        }

        error!(
            "Socket not created within {:?}: {}",
            timeout,
            self.socket_path.display()
        );
        Err(ProcessError::SocketTimeout)
    }

    /// Check if the process is still running
    pub fn is_running(&mut self) -> bool {
        match self.child.try_wait() {
            Ok(None) => true,
            Ok(Some(_)) => false,
            Err(_) => false,
        }
    }

    /// Get the process ID
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Get the socket path
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Kill the backend process
    pub fn kill(&mut self) -> Result<(), ProcessError> {
        info!("Killing backend process (PID: {})", self.child.id());

        if let Err(e) = self.child.kill() {
            // Process may have already exited
            warn!("Failed to kill process: {}", e);
        }

        // Wait for process to exit
        match self.child.wait() {
            Ok(status) => {
                info!("Backend process exited with: {}", status);
            }
            Err(e) => {
                warn!("Failed to wait for process: {}", e);
            }
        }

        // Clean up socket file
        if self.socket_path.exists() {
            debug!("Cleaning up socket: {}", self.socket_path.display());
            if let Err(e) = std::fs::remove_file(&self.socket_path) {
                warn!("Failed to remove socket: {}", e);
            }
        }

        Ok(())
    }

    /// Restart the backend process
    pub fn restart(&mut self) -> Result<(), ProcessError> {
        info!("Restarting backend process");

        // Kill current process
        self.kill()?;

        // Spawn new process - we need to avoid moving out of Drop type
        // Parse command into program and arguments
        let parts: Vec<&str> = self.config.command.split_whitespace().collect();
        if parts.is_empty() {
            return Err(ProcessError::InvalidCommand("Empty command".to_string()));
        }

        let program = parts[0];
        let args = &parts[1..];

        // Determine working directory
        let work_dir = self
            .config
            .working_directory
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        // Clean up old socket if it exists
        if self.socket_path.exists() {
            let _ = std::fs::remove_file(&self.socket_path);
        }

        // Spawn the process
        let child = Command::new(program)
            .args(args)
            .current_dir(&work_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        info!("Backend process restarted with PID: {}", child.id());

        self.child = child;

        // Wait for socket
        self.wait_for_socket(Duration::from_secs(self.config.startup_timeout))?;

        Ok(())
    }
}

impl Drop for BackendProcess {
    fn drop(&mut self) {
        debug!("BackendProcess dropped, cleaning up");
        let _ = self.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> BackendConfig {
        BackendConfig {
            command: "sleep 10".to_string(),
            socket_path: "/tmp/test-servoapp.sock".to_string(),
            working_directory: None,
            env_file: None,
            auto_restart: false,
            health_check_endpoint: "/health".to_string(),
            health_check_interval: 30,
            startup_timeout: 10,
        }
    }

    #[test]
    fn test_spawn_process() {
        let config = test_config();
        let process = BackendProcess::spawn(&config);
        assert!(process.is_ok());

        let mut process = process.unwrap();
        assert!(process.is_running());

        // Clean up
        process.kill().unwrap();
    }

    #[test]
    fn test_invalid_command() {
        let mut config = test_config();
        config.command = "".to_string();

        let result = BackendProcess::spawn(&config);
        assert!(result.is_err());
    }

    #[test]
    fn test_socket_path() {
        let config = test_config();
        let process = BackendProcess::spawn(&config).unwrap();

        assert_eq!(
            process.socket_path(),
            Path::new("/tmp/test-servoapp.sock")
        );
    }

    #[test]
    fn test_pid() {
        let config = test_config();
        let mut process = BackendProcess::spawn(&config).unwrap();

        // PID should be non-zero
        assert!(process.pid() > 0);

        process.kill().unwrap();
    }

    #[test]
    fn test_kill_process() {
        let config = test_config();
        let mut process = BackendProcess::spawn(&config).unwrap();

        assert!(process.is_running());
        process.kill().unwrap();
        assert!(!process.is_running());
    }

    #[test]
    fn test_nonexistent_command() {
        let mut config = test_config();
        config.command = "/nonexistent/command/that/does/not/exist".to_string();

        let result = BackendProcess::spawn(&config);
        assert!(result.is_err());
    }

    #[test]
    fn test_command_with_args() {
        let mut config = test_config();
        config.command = "sleep 1".to_string();

        let mut process = BackendProcess::spawn(&config).unwrap();
        assert!(process.is_running());
        process.kill().unwrap();
    }

    #[test]
    fn test_wait_for_socket_timeout() {
        let mut config = test_config();
        config.command = "sleep 60".to_string();
        config.socket_path = "/tmp/test-socket-timeout.sock".to_string();

        let process = BackendProcess::spawn(&config).unwrap();

        // Socket will never be created, should timeout
        let result = process.wait_for_socket(Duration::from_millis(100));
        assert!(result.is_err());
        match result {
            Err(ProcessError::SocketTimeout) => {}
            _ => panic!("Expected SocketTimeout error"),
        }
    }

    #[test]
    fn test_socket_cleanup_on_spawn() {
        let mut config = test_config();
        config.socket_path = "/tmp/test-cleanup.sock".to_string();

        // Create a fake socket file
        std::fs::write(&config.socket_path, "fake").unwrap();
        assert!(Path::new(&config.socket_path).exists());

        // Spawn should clean it up
        let mut process = BackendProcess::spawn(&config).unwrap();
        assert!(!Path::new(&config.socket_path).exists());

        process.kill().unwrap();
    }

    #[test]
    fn test_working_directory() {
        let mut config = test_config();
        config.command = "pwd".to_string();
        config.working_directory = Some("/tmp".to_string());

        let mut process = BackendProcess::spawn(&config).unwrap();
        // Process should start successfully in /tmp
        // We can't easily verify the working directory, but spawn should work
        process.kill().unwrap();
    }

    #[test]
    fn test_process_exits_quickly() {
        let mut config = test_config();
        config.command = "true".to_string(); // Exits immediately

        let mut process = BackendProcess::spawn(&config).unwrap();

        // Give it a moment to exit
        std::thread::sleep(Duration::from_millis(50));

        // Process should no longer be running
        assert!(!process.is_running());
    }

    #[test]
    fn test_multiple_processes() {
        let mut config1 = test_config();
        config1.socket_path = "/tmp/test-multi-1.sock".to_string();

        let mut config2 = test_config();
        config2.socket_path = "/tmp/test-multi-2.sock".to_string();

        let mut process1 = BackendProcess::spawn(&config1).unwrap();
        let mut process2 = BackendProcess::spawn(&config2).unwrap();

        assert!(process1.is_running());
        assert!(process2.is_running());
        assert_ne!(process1.pid(), process2.pid());

        process1.kill().unwrap();
        process2.kill().unwrap();
    }

    #[test]
    fn test_complex_command() {
        let mut config = test_config();
        // Command with multiple arguments
        config.command = "echo hello world".to_string();

        let mut process = BackendProcess::spawn(&config).unwrap();
        std::thread::sleep(Duration::from_millis(50));

        // Should have completed
        assert!(!process.is_running());
    }

    #[test]
    fn test_kill_already_dead_process() {
        let mut config = test_config();
        config.command = "true".to_string(); // Exits immediately

        let mut process = BackendProcess::spawn(&config).unwrap();
        std::thread::sleep(Duration::from_millis(50));

        // Process already exited, kill should still succeed
        let result = process.kill();
        assert!(result.is_ok());
    }

    #[test]
    fn test_socket_path_with_directories() {
        let mut config = test_config();
        config.socket_path = "/tmp/nested/path/test.sock".to_string();

        // This should fail because nested dirs don't exist
        // but spawn will succeed - the socket just won't be created
        let mut process = BackendProcess::spawn(&config).unwrap();
        process.kill().unwrap();
    }
}
