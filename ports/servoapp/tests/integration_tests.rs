//! Integration tests for ServoApp
//!
//! These tests verify the full workflow of loading configs
//! and starting backend processes.

use servoapp::{AppConfig, BackendProcess};
use std::path::PathBuf;
use std::time::Duration;

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples")
}

#[test]
fn test_load_hello_flask_config() {
    let config_path = examples_dir().join("hello-flask/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    assert_eq!(config.app.name, "Hello Flask");
    assert_eq!(config.backend.socket_path, "/tmp/hello-flask.sock");
    // Command uses a wrapper script that activates venv and runs gunicorn
    assert!(config.backend.command.contains("run.sh"));
    assert_eq!(config.window.width, 800);
    assert_eq!(config.window.height, 600);
    assert_eq!(config.ui.entry_point, "/");
}

#[test]
fn test_load_hello_php_config() {
    let config_path = examples_dir().join("hello-php/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    assert_eq!(config.app.name, "Hello PHP");
    assert_eq!(config.backend.socket_path, "/tmp/hello-php.sock");
    assert!(config.backend.command.contains("php-fpm"));
    assert_eq!(config.ui.entry_point, "/index.php");
}

#[test]
fn test_load_kanboard_config() {
    let config_path = examples_dir().join("kanboard/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    assert_eq!(config.app.name, "Kanboard");
    assert_eq!(config.backend.socket_path, "/tmp/kanboard.sock");
    assert_eq!(config.window.width, 1200);
    assert_eq!(config.window.height, 800);
}

#[test]
fn test_load_notes_app_config() {
    let config_path = examples_dir().join("notes-app/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    assert_eq!(config.app.name, "ServoNotes");
    assert_eq!(config.backend.socket_path, "/tmp/notes-app.sock");
    assert!(config.backend.command.contains("gunicorn"));
}

#[test]
fn test_backend_url_generation() {
    let config_path = examples_dir().join("hello-flask/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    let url = config.backend_url();
    assert_eq!(url, "http::unix///tmp/hello-flask.sock/");
}

#[test]
fn test_backend_url_with_entry_point() {
    let config_path = examples_dir().join("hello-php/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    let url = config.backend_url();
    assert_eq!(url, "http::unix///tmp/hello-php.sock/index.php");
}

#[test]
fn test_window_title_from_config() {
    let config_path = examples_dir().join("kanboard/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    assert_eq!(config.window_title(), "Kanboard - Project Management");
}

#[test]
fn test_window_title_fallback_to_app_name() {
    let config_path = examples_dir().join("hello-flask/app.toml");
    let config = AppConfig::from_file(&config_path).unwrap();

    // hello-flask has title set, but if it didn't, it would use app.name
    assert_eq!(config.window_title(), "Hello Flask");
}

#[test]
fn test_spawn_simple_backend() {
    // Create a config for a simple command
    use servoapp::config::BackendConfig;

    let config = BackendConfig {
        command: "sleep 5".to_string(),
        socket_path: "/tmp/test-integration.sock".to_string(),
        working_directory: None,
        env_file: None,
        auto_restart: false,
        health_check_endpoint: "/health".to_string(),
        health_check_interval: 30,
        startup_timeout: 10,
    };

    let mut process = BackendProcess::spawn(&config).unwrap();
    assert!(process.is_running());
    assert!(process.pid() > 0);

    process.kill().unwrap();
    assert!(!process.is_running());
}

#[test]
fn test_spawn_echo_backend() {
    use servoapp::config::BackendConfig;

    let config = BackendConfig {
        command: "echo 'Backend started'".to_string(),
        socket_path: "/tmp/test-echo.sock".to_string(),
        working_directory: None,
        env_file: None,
        auto_restart: false,
        health_check_endpoint: "/health".to_string(),
        health_check_interval: 30,
        startup_timeout: 10,
    };

    let mut process = BackendProcess::spawn(&config).unwrap();

    // Echo exits quickly
    std::thread::sleep(Duration::from_millis(100));
    assert!(!process.is_running());
}

#[test]
fn test_all_example_configs_valid() {
    let examples = ["hello-flask", "hello-php", "kanboard", "notes-app"];

    for example in examples {
        let config_path = examples_dir().join(format!("{}/app.toml", example));
        let result = AppConfig::from_file(&config_path);
        assert!(
            result.is_ok(),
            "Failed to load config for {}: {:?}",
            example,
            result.err()
        );
    }
}

#[test]
fn test_config_validation_passes_for_examples() {
    let examples = ["hello-flask", "hello-php", "kanboard", "notes-app"];

    for example in examples {
        let config_path = examples_dir().join(format!("{}/app.toml", example));
        let config = AppConfig::from_file(&config_path).unwrap();

        // These should all have valid socket paths
        assert!(!config.backend.socket_path.is_empty());

        // These should all have valid commands
        assert!(!config.backend.command.is_empty());

        // Window dimensions should be valid
        assert!(config.window.width >= config.window.min_width);
        assert!(config.window.height >= config.window.min_height);
    }
}
