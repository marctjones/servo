/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! ServoApp entry point
//!
//! A language-agnostic desktop application framework using Servo + Unix Domain Sockets.
//!
//! Usage:
//!   servoapp [OPTIONS] [CONFIG_FILE]
//!
//! Examples:
//!   servoapp                    # Uses app.toml in current directory
//!   servoapp myapp.toml         # Uses specified config file
//!   servoapp --dev app.toml     # Enable developer tools
//!   servoapp --width 1200 --height 800 app.toml  # Override window size

use clap::Parser;
use log::{error, info, warn};
use servoapp::{AppConfig, BackendProcess};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// Initialize crypto provider for rustls
fn init_crypto() {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Error initializing crypto provider");
}

/// ServoApp - Language-agnostic desktop application framework
#[derive(Parser, Debug)]
#[command(name = "servoapp")]
#[command(version)]
#[command(about = "Run desktop apps with Servo browser engine")]
#[command(long_about = r#"
ServoApp allows you to build desktop applications using any backend
language (Python, PHP, Go, Ruby, etc.) with Servo as the rendering engine.

The backend serves HTML/CSS/JS over a Unix Domain Socket, and Servo
displays it in a native window without browser chrome.

EXAMPLES:
    servoapp                         Run with app.toml in current directory
    servoapp myapp.toml              Run with specified config
    servoapp --dev app.toml          Enable developer tools
    servoapp --width 1200 app.toml   Override window width
"#)]
struct Cli {
    /// Path to app.toml configuration file
    #[arg(default_value = "app.toml")]
    config: PathBuf,

    /// Enable developer tools
    #[arg(short, long)]
    dev: bool,

    /// Override window width
    #[arg(long)]
    width: Option<u32>,

    /// Override window height
    #[arg(long)]
    height: Option<u32>,

    /// Skip health checks
    #[arg(long)]
    no_health_check: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    // Parse command line arguments
    let cli = Cli::parse();

    // Initialize logging
    let log_level = if cli.verbose { "debug" } else { "info" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level))
        .format_timestamp(None)
        .init();

    // Initialize crypto provider for rustls (must be done before Servo)
    init_crypto();

    // Run the application
    if let Err(e) = run(cli) {
        error!("Application error: {}", e);
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    // Check if config file exists
    if !cli.config.exists() {
        return Err(format!("Config file not found: {}", cli.config.display()).into());
    }

    info!("Loading config from: {}", cli.config.display());

    // Parse configuration
    let mut config = AppConfig::from_file(&cli.config)?;

    // Apply CLI overrides
    if let Some(width) = cli.width {
        config.window.width = width;
    }
    if let Some(height) = cli.height {
        config.window.height = height;
    }
    if cli.dev {
        config.ui.dev_tools = true;
    }

    info!("=================================");
    info!("  ServoApp - {}", config.app.name);
    info!("  Version: {}", config.app.version);
    info!("=================================");

    // Load environment file if configured
    if let Err(e) = config.load_env_file() {
        warn!("Failed to load env file: {}", e);
    }

    // Start backend process
    info!("Starting backend: {}", config.backend.command);
    let backend = BackendProcess::spawn(&config.backend)?;

    // Wait for socket to be ready
    let timeout = Duration::from_secs(config.backend.startup_timeout);
    backend.wait_for_socket(timeout)?;

    info!("Backend ready!");

    // Get the URL to load
    let url = config.backend_url();
    info!("Application URL: {}", url);

    // Set up signal handler for clean shutdown
    let backend_for_signal = Arc::new(std::sync::Mutex::new(Some(backend)));
    let backend_clone = backend_for_signal.clone();

    ctrlc::set_handler(move || {
        info!("Received Ctrl+C, shutting down...");
        if let Some(mut backend) = backend_clone.lock().unwrap().take() {
            let _ = backend.kill();
        }
        std::process::exit(0);
    })
    .expect("Error setting Ctrl+C handler");

    // Run the Servo window
    info!("Launching Servo window...");

    // Run the window event loop
    let result = servoapp::window::run(config);

    // Clean up backend
    info!("Shutting down...");
    if let Some(mut backend) = backend_for_signal.lock().unwrap().take() {
        backend.kill()?;
    }

    match result {
        Ok(()) => {
            info!("Goodbye!");
            Ok(())
        },
        Err(e) => {
            error!("Window error: {}", e);
            Err(e.into())
        },
    }
}
