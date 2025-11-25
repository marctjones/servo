/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Health check monitoring for backend processes

use crate::config::BackendConfig;
use crate::process::{BackendProcess, ProcessError};
use http_body_util::Empty;
use hyper::Request;
use hyper::body::Bytes;
use hyper_util::client::legacy::Client;
use hyperlocal::{UnixClientExt, UnixConnector, Uri};
use log::{debug, error, info, warn};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;
use thiserror::Error;
use tokio::sync::Mutex;
use tokio::time::interval;

#[derive(Error, Debug)]
pub enum HealthError {
    #[error("Health check failed: {0}")]
    CheckFailed(String),

    #[error("Backend not responding")]
    NotResponding,

    #[error("Max restart attempts reached")]
    MaxRestartsReached,

    #[error("Process error: {0}")]
    Process(#[from] ProcessError),
}

/// Health check result
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Unhealthy,
    Unknown,
}

/// Configuration for health checker
pub struct HealthCheckerConfig {
    /// Health check endpoint (e.g., "/health")
    pub endpoint: String,
    /// Socket path for the backend
    pub socket_path: String,
    /// Interval between health checks
    pub interval: Duration,
    /// Whether auto-restart is enabled
    pub auto_restart: bool,
    /// Maximum number of restart attempts
    pub max_restarts: u32,
    /// Timeout for health check requests
    pub timeout: Duration,
}

impl From<&BackendConfig> for HealthCheckerConfig {
    fn from(config: &BackendConfig) -> Self {
        Self {
            endpoint: config.health_check_endpoint.clone(),
            socket_path: config.socket_path.clone(),
            interval: Duration::from_secs(config.health_check_interval),
            auto_restart: config.auto_restart,
            max_restarts: 3,
            timeout: Duration::from_secs(5),
        }
    }
}

/// Health checker that monitors the backend process
pub struct HealthChecker {
    config: HealthCheckerConfig,
    running: Arc<AtomicBool>,
    status: Arc<std::sync::Mutex<HealthStatus>>,
    restart_count: Arc<AtomicU32>,
}

impl HealthChecker {
    pub fn new(config: HealthCheckerConfig) -> Self {
        Self {
            config,
            running: Arc::new(AtomicBool::new(false)),
            status: Arc::new(std::sync::Mutex::new(HealthStatus::Unknown)),
            restart_count: Arc::new(AtomicU32::new(0)),
        }
    }

    /// Start the health checker in the background
    pub fn start(
        &self,
        backend: Arc<Mutex<BackendProcess>>,
    ) -> tokio::task::JoinHandle<Result<(), HealthError>> {
        let config = HealthCheckerConfig {
            endpoint: self.config.endpoint.clone(),
            socket_path: self.config.socket_path.clone(),
            interval: self.config.interval,
            auto_restart: self.config.auto_restart,
            max_restarts: self.config.max_restarts,
            timeout: self.config.timeout,
        };
        let running = self.running.clone();
        let status = self.status.clone();
        let restart_count = self.restart_count.clone();

        running.store(true, Ordering::SeqCst);

        tokio::spawn(async move {
            let mut interval = interval(config.interval);

            while running.load(Ordering::SeqCst) {
                interval.tick().await;

                let health_result =
                    check_health(&config.socket_path, &config.endpoint, config.timeout).await;

                match health_result {
                    Ok(true) => {
                        debug!("Health check passed");
                        *status.lock().unwrap() = HealthStatus::Healthy;
                        restart_count.store(0, Ordering::SeqCst);
                    },
                    Ok(false) | Err(_) => {
                        warn!("Health check failed");
                        *status.lock().unwrap() = HealthStatus::Unhealthy;

                        if config.auto_restart {
                            let count = restart_count.fetch_add(1, Ordering::SeqCst);
                            if count >= config.max_restarts {
                                error!("Max restart attempts ({}) reached", config.max_restarts);
                                return Err(HealthError::MaxRestartsReached);
                            }

                            info!("Attempting to restart backend (attempt {})", count + 1);
                            let mut backend_guard = backend.lock().await;
                            if let Err(e) = backend_guard.restart() {
                                error!("Failed to restart backend: {}", e);
                            } else {
                                info!("Backend restarted successfully");
                            }
                        }
                    },
                }
            }

            Ok(())
        })
    }

    /// Stop the health checker
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    /// Get the current health status
    pub fn status(&self) -> HealthStatus {
        *self.status.lock().unwrap()
    }

    /// Get the number of restarts performed
    pub fn restart_count(&self) -> u32 {
        self.restart_count.load(Ordering::SeqCst)
    }
}

/// Perform a health check against the backend
async fn check_health(
    socket_path: &str,
    endpoint: &str,
    timeout: Duration,
) -> Result<bool, HealthError> {
    let client: Client<UnixConnector, Empty<Bytes>> = Client::unix();

    let uri = Uri::new(socket_path, endpoint);

    let request = Request::builder()
        .uri(uri)
        .header("Host", "localhost")
        .body(Empty::<Bytes>::new())
        .map_err(|e| HealthError::CheckFailed(e.to_string()))?;

    let result = tokio::time::timeout(timeout, client.request(request)).await;

    match result {
        Ok(Ok(response)) => {
            let status = response.status();
            debug!("Health check response: {}", status);
            Ok(status.is_success())
        },
        Ok(Err(e)) => {
            debug!("Health check request failed: {}", e);
            Err(HealthError::CheckFailed(e.to_string()))
        },
        Err(_) => {
            debug!("Health check timed out");
            Err(HealthError::NotResponding)
        },
    }
}

/// Simple health check function (non-async)
pub fn check_health_sync(socket_path: &str, endpoint: &str) -> Result<bool, HealthError> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| HealthError::CheckFailed(e.to_string()))?;

    rt.block_on(check_health(socket_path, endpoint, Duration::from_secs(5)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_checker_config_from_backend_config() {
        let backend_config = BackendConfig {
            command: "python app.py".to_string(),
            socket_path: "/tmp/test.sock".to_string(),
            working_directory: None,
            env_file: None,
            auto_restart: true,
            health_check_endpoint: "/health".to_string(),
            health_check_interval: 30,
            startup_timeout: 10,
        };

        let config = HealthCheckerConfig::from(&backend_config);
        assert_eq!(config.endpoint, "/health");
        assert_eq!(config.socket_path, "/tmp/test.sock");
        assert_eq!(config.interval, Duration::from_secs(30));
        assert!(config.auto_restart);
    }

    #[test]
    fn test_health_checker_initial_status() {
        let config = HealthCheckerConfig {
            endpoint: "/health".to_string(),
            socket_path: "/tmp/test.sock".to_string(),
            interval: Duration::from_secs(30),
            auto_restart: false,
            max_restarts: 3,
            timeout: Duration::from_secs(5),
        };

        let checker = HealthChecker::new(config);
        assert_eq!(checker.status(), HealthStatus::Unknown);
        assert_eq!(checker.restart_count(), 0);
    }

    #[test]
    fn test_health_checker_stop() {
        let config = HealthCheckerConfig {
            endpoint: "/health".to_string(),
            socket_path: "/tmp/test.sock".to_string(),
            interval: Duration::from_secs(30),
            auto_restart: false,
            max_restarts: 3,
            timeout: Duration::from_secs(5),
        };

        let checker = HealthChecker::new(config);
        checker.running.store(true, Ordering::SeqCst);
        assert!(checker.running.load(Ordering::SeqCst));

        checker.stop();
        assert!(!checker.running.load(Ordering::SeqCst));
    }
}
