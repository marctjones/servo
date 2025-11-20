# ServoApp P1 Features: Detailed Implementation Guide

**Generated**: November 2025
**Based on**: Codebase analysis

---

## Overview

This document provides detailed technical implementation plans for the four P1 (Critical) features required to complete ServoApp MVP:

1. **SA-P1-1**: Connect JavaScript Bridge (3-5 days)
2. **SA-P1-2**: Fix Command Injection (< 1 day)
3. **SA-P1-3**: External Links to System Browser (1-2 days)
4. **SA-P1-4**: Fix Test Failures (1-2 days)

**Total Effort**: 6-10 days

**Recommended Order**: SA-P1-2 → SA-P1-4 → SA-P1-3 → SA-P1-1

---

## SA-P1-1: Connect JavaScript Bridge

**Effort**: 3-5 days | **Files**: `window.rs`, `bridge.rs`, new `protocol.rs`

### Problem

The `NativeBridge` struct (bridge.rs:97) and `SERVOAPP_JS` injection script (bridge.rs:324) exist but are never connected to the Servo WebView.

### Solution: Custom Protocol Handler

Create a `servoapp://` protocol that JavaScript can fetch to invoke native methods.

### Step 1: Add Dependencies

**File**: `ports/servoapp/Cargo.toml`

```toml
# Add after raw-window-handle
net_traits = { path = "../../components/shared/net" }
servo_url = { path = "../../components/url" }
http = { workspace = true }
urlencoding = "2.1"
```

### Step 2: Create Protocol Handler

**New File**: `ports/servoapp/src/protocol.rs`

```rust
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Custom servoapp:// protocol handler for native bridge communication

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use headers::HeaderValue;
use net_traits::http_status::HttpStatus;
use net_traits::request::Request;
use net_traits::response::{Response, ResponseBody};
use net_traits::{NetworkError, ResourceFetchTiming};
use servo::net::protocols::{DoneChannel, FetchContext, ProtocolHandler};
use serde_json::{json, Value};

use crate::bridge::NativeBridge;

pub struct ServoAppProtocolHandler {
    bridge: Arc<Mutex<NativeBridge>>,
}

impl ServoAppProtocolHandler {
    pub fn new(bridge: Arc<Mutex<NativeBridge>>) -> Self {
        Self { bridge }
    }
}

impl ProtocolHandler for ServoAppProtocolHandler {
    fn load(
        &self,
        request: &mut Request,
        _done_chan: &mut DoneChannel,
        _context: &FetchContext,
    ) -> Pin<Box<dyn Future<Output = Response> + Send>> {
        let url = request.current_url();
        let path = url.path();
        let query = url.query().unwrap_or("");

        let response = if path.starts_with("/bridge/") {
            let method = &path[8..];

            let params: Value = if let Some(params_str) = query
                .split('&')
                .find(|s| s.starts_with("params="))
                .map(|s| &s[7..])
            {
                serde_json::from_str(
                    &urlencoding::decode(params_str).unwrap_or_default()
                ).unwrap_or(json!({}))
            } else {
                json!({})
            };

            let result = if let Ok(mut bridge) = self.bridge.lock() {
                bridge.handle(method, params)
            } else {
                json!({ "error": "Failed to acquire bridge lock" })
            };

            let body = serde_json::to_vec(&result).unwrap_or_default();
            let mut response = Response::new(url, ResourceFetchTiming::new(request.timing_type()));
            *response.body.lock().unwrap() = ResponseBody::Done(body);
            response.headers.insert(
                http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            response.status = HttpStatus::default();
            response
        } else {
            Response::network_error(NetworkError::Internal(
                format!("Invalid servoapp URL path: {}", path)
            ))
        };

        Box::pin(std::future::ready(response))
    }

    fn is_fetchable(&self) -> bool {
        true
    }

    fn is_secure(&self) -> bool {
        true
    }
}
```

### Step 3: Update lib.rs

Add after line 48:
```rust
pub mod protocol;
pub use protocol::ServoAppProtocolHandler;
```

### Step 4: Modify window.rs

**Change NativeBridge type** (line 312):
```rust
native_bridge: Arc<Mutex<NativeBridge>>,
```

**Update ServoApp::new()** (lines 316-337):
```rust
native_bridge: Arc::new(Mutex::new(NativeBridge::new())),
```

**Update Servo initialization** (lines 378-409):
```rust
// Initialize UserContentManager with bridge script
let mut user_content_manager = UserContentManager::new();
let injection_script = get_injection_script(&self.config.app.name, &self.config.app.version);
user_content_manager.add_script(injection_script);

// Create protocol registry with servoapp:// handler
let mut protocol_registry = servo::net::protocols::ProtocolRegistry::with_internal_protocols();
let protocol_handler = ServoAppProtocolHandler::new(self.native_bridge.clone());
if let Err(e) = protocol_registry.register("servoapp", protocol_handler) {
    error!("Failed to register servoapp protocol: {:?}", e);
}

let servo = ServoBuilder::new(window.rendering_context())
    .opts(self.opts.clone())
    .preferences(self.preferences.clone())
    .user_content_manager(user_content_manager)
    .protocol_registry(protocol_registry)
    .event_loop_waker(waker)
    .build();
```

### Step 5: Update SERVOAPP_JS

**File**: `bridge.rs`, lines 371-391

Replace `_invoke` method:
```javascript
async _invoke(method, params) {
    const url = `servoapp://bridge/${method}?params=${encodeURIComponent(JSON.stringify(params))}`;

    try {
        const response = await fetch(url);
        const result = await response.json();

        if (result && result.error) {
            throw new Error(result.error);
        }

        return result;
    } catch (error) {
        throw new Error(`ServoApp bridge error: ${error.message}`);
    }
}
```

---

## SA-P1-2: Fix Command Injection

**Effort**: < 1 day | **Files**: `process.rs`, `Cargo.toml`

### Problem

Line 44 in `process.rs` is vulnerable:
```rust
let parts: Vec<&str> = config.command.split_whitespace().collect();
```

### Solution

### Step 1: Add Dependency

**File**: `Cargo.toml`
```toml
shlex = "1.3"
```

### Step 2: Fix spawn() method (lines 42-50)

```rust
pub fn spawn(config: &BackendConfig) -> Result<Self, ProcessError> {
    // Parse command safely using shell lexer
    let parts = shlex::split(&config.command).ok_or_else(|| {
        ProcessError::InvalidCommand(format!(
            "Failed to parse command (unmatched quotes?): {}",
            config.command
        ))
    })?;

    if parts.is_empty() {
        return Err(ProcessError::InvalidCommand("Empty command".to_string()));
    }

    let program = &parts[0];
    let args: Vec<&str> = parts[1..].iter().map(|s| s.as_str()).collect();

    // ... rest of spawn
```

### Step 3: Fix restart() method (lines 182-189)

Same pattern as spawn().

### Step 4: Add Tests

```rust
#[test]
fn test_command_with_quoted_args() {
    let mut config = test_config();
    config.command = r#"echo "hello world""#.to_string();

    let mut process = BackendProcess::spawn(&config).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert!(!process.is_running());
}

#[test]
fn test_command_with_unmatched_quote() {
    let mut config = test_config();
    config.command = r#"echo "unmatched"#.to_string();

    let result = BackendProcess::spawn(&config);
    assert!(matches!(result, Err(ProcessError::InvalidCommand(_))));
}
```

---

## SA-P1-3: External Links to System Browser

**Effort**: 1-2 days | **Files**: `window.rs`, `Cargo.toml`

### Problem

Config has `external_links: "system_browser"` but no implementation.

### Solution

### Step 1: Add Dependency

**File**: `Cargo.toml`
```toml
open = "5"
```

### Step 2: Update ServoAppDelegate

```rust
struct ServoAppDelegate {
    title: RefCell<String>,
    url: RefCell<String>,
    backend_socket_path: String,
    external_links_behavior: String,
}

impl ServoAppDelegate {
    fn new(socket_path: String, external_links: String) -> Self {
        Self {
            title: RefCell::new(String::new()),
            url: RefCell::new(String::new()),
            backend_socket_path: socket_path,
            external_links_behavior: external_links,
        }
    }
}
```

### Step 3: Add Helper Function

```rust
fn is_internal_url(url: &servo::url::Url, socket_path: &str) -> bool {
    match url.scheme() {
        "servoapp" | "data" | "blob" => return true,
        _ => {}
    }

    let url_str = url.as_str();
    if url_str.starts_with("http::unix//") {
        let path_part = &url_str[12..];
        if let Some(idx) = path_part[1..].find('/') {
            let url_socket = &path_part[..idx + 1];
            return url_socket == socket_path;
        }
    }

    false
}
```

### Step 4: Implement request_navigation

```rust
fn request_navigation(&self, _webview: WebView, navigation_request: NavigationRequest) {
    let url = &navigation_request.url;

    if is_internal_url(url, &self.backend_socket_path) {
        navigation_request.allow();
        return;
    }

    match self.external_links_behavior.as_str() {
        "system_browser" => {
            let _ = open::that(url.as_str());
            navigation_request.deny();
        }
        "in_app" => navigation_request.allow(),
        "block" => navigation_request.deny(),
        _ => {
            let _ = open::that(url.as_str());
            navigation_request.deny();
        }
    }
}
```

---

## SA-P1-4: Fix Test Failures

**Effort**: 1-2 days | **Files**: Various

### Issues

1. No CI configuration
2. Tests need display server for UI components
3. Missing test fixtures

### Solution

### Step 1: Add headless_tests Feature

**File**: `Cargo.toml`
```toml
[features]
default = ["max_log_level"]
max_log_level = ["log/release_max_level_info"]
headless_tests = []
```

### Step 2: Update bridge.rs for Headless Mode

Wrap dialog methods:
```rust
fn show_open_dialog(&self, params: Value) -> Result<Value, BridgeError> {
    #[cfg(feature = "headless_tests")]
    {
        return Ok(serde_json::to_value(FileDialogResult {
            cancelled: true,
            paths: vec![],
        }).unwrap());
    }

    #[cfg(not(feature = "headless_tests"))]
    {
        // existing implementation
    }
}
```

### Step 3: Create CI Workflow

**New File**: `.github/workflows/servoapp.yml`

```yaml
name: ServoApp CI

on:
  push:
    paths:
      - 'ports/servoapp/**'
  pull_request:
    paths:
      - 'ports/servoapp/**'

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install Rust
        uses: dtolnay/rust-action@stable
      - name: Install dependencies
        run: |
          sudo apt-get update
          sudo apt-get install -y libgtk-3-dev libdbus-1-dev
      - name: Run tests
        run: |
          cd ports/servoapp
          cargo test --features headless_tests
```

---

## Success Criteria

- [ ] `window.servoApp.showNotification('title', 'body')` works
- [ ] `window.servoApp.getAppInfo()` returns app info
- [ ] External links open system browser
- [ ] Quoted command arguments work
- [ ] All tests pass in CI

---

## Quick Reference: Files to Modify

| Feature | Files to Change |
|---------|-----------------|
| SA-P1-1 | `Cargo.toml`, `lib.rs`, `window.rs`, `bridge.rs`, NEW `protocol.rs` |
| SA-P1-2 | `Cargo.toml`, `process.rs` |
| SA-P1-3 | `Cargo.toml`, `window.rs` |
| SA-P1-4 | `Cargo.toml`, `bridge.rs`, NEW `.github/workflows/servoapp.yml` |
