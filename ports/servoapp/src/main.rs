/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! ServoApp entry point
//!
//! Usage:
//!   servoapp [CONFIG_FILE]
//!
//! If CONFIG_FILE is not specified, defaults to "app.toml" in current directory.

use log::{error, info};
use servoapp::{AppConfig, BackendProcess};
use std::env;
use std::path::PathBuf;
use std::time::Duration;

fn main() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp(None)
        .init();

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    let config_path = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        PathBuf::from("app.toml")
    };

    // Run the application
    if let Err(e) = run(config_path) {
        error!("Application error: {}", e);
        std::process::exit(1);
    }
}

fn run(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Check if config file exists
    if !config_path.exists() {
        return Err(format!("Config file not found: {}", config_path.display()).into());
    }

    info!("Loading config from: {}", config_path.display());

    // Parse configuration
    let config = AppConfig::from_file(&config_path)?;

    info!("=================================");
    info!("  ServoApp - {}", config.app.name);
    info!("  Version: {}", config.app.version);
    info!("=================================");

    // Start backend process
    info!("Starting backend: {}", config.backend.command);
    let mut backend = BackendProcess::spawn(&config.backend)?;

    // Wait for socket to be ready
    let timeout = Duration::from_secs(config.backend.startup_timeout);
    backend.wait_for_socket(timeout)?;

    info!("Backend ready!");

    // Get the URL to load
    let url = config.backend_url();
    info!("Application URL: {}", url);

    // For now, just print instructions
    // In the full implementation, we would launch a Servo window here
    println!();
    println!("=================================");
    println!("  {} is running!", config.app.name);
    println!("=================================");
    println!();
    println!("Backend PID: {}", backend.pid());
    println!("Socket: {}", backend.socket_path().display());
    println!("URL: {}", url);
    println!();
    println!("To test with Servo browser:");
    println!("  ./target/debug/servo \"{}\"", url);
    println!();
    println!("To test with curl:");
    println!(
        "  curl --unix-socket {} http://localhost{}",
        config.backend.socket_path, config.ui.entry_point
    );
    println!();
    println!("Press Ctrl+C to stop...");
    println!();

    // Wait for Ctrl+C
    let (tx, rx) = std::sync::mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = tx.send(());
    })
    .expect("Error setting Ctrl+C handler");

    // Wait for signal
    rx.recv().ok();

    println!();
    info!("Shutting down...");

    // Kill backend (happens automatically in Drop, but let's be explicit)
    backend.kill()?;

    info!("Goodbye!");

    Ok(())
}
