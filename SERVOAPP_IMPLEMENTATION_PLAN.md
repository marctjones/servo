# ServoApp Implementation Plan

A language-agnostic desktop application framework using Servo + Unix Domain Sockets.

---

## Executive Summary

**ServoApp** enables developers to build desktop applications using any backend language (Python, PHP, Go, Ruby, etc.) with Servo as the rendering engine. Communication happens over Unix Domain Sockets, allowing existing web applications to run as native desktop apps.

### Key Value Propositions
- **Language Freedom**: Use any backend technology
- **Leverage Existing Apps**: Wrap existing web applications (Kanboard, etc.)
- **Lightweight**: Servo is smaller than Chromium
- **Rust Safety**: Memory-safe browser engine

---

## Current Implementation Status

### Completed ✅

| Component | Status | Tests | Notes |
|-----------|--------|-------|-------|
| Config Parsing | ✅ Complete | 22 tests | TOML parsing, validation, defaults |
| Process Management | ✅ Complete | 13 tests | Spawn, monitor, kill, cleanup |
| Main Entry Point | ⚠️ 75% | - | Args, signals, cleanup work; window pending |
| hello-flask Example | ✅ Ready | - | Flask + Gunicorn backend |
| hello-php Example | ✅ Ready | - | PHP-FPM backend |
| notes-app Example | ✅ Ready | - | Native APIs via backend |
| Integration Tests | ✅ Complete | 13 tests | Config loading, URL generation |

### Remaining Work ❌

| Component | Priority | Effort | Dependencies |
|-----------|----------|--------|--------------|
| Servo Window Integration | **Critical** | 3-4 days | libservo |
| Health Check Monitoring | Medium | 1 day | Process module |
| Environment File Loading | Low | 0.5 day | Config module |
| Auto-restart Logic | Medium | 1 day | Process module |
| Native Bridge APIs | High | 3-4 days | Window integration |
| Packaging/Distribution | Low | 2-3 days | All above |

---

## Implementation Phases

### Phase 1: Servo Window Integration (Critical Path)
**Duration: 3-4 days**
**Goal: Launch Servo window displaying backend content**

#### 1.1 Add Servo Dependencies
```toml
# ports/servoapp/Cargo.toml
[dependencies]
# Existing deps...

# Servo integration
libservo = { path = "../../components/servo" }
servo_config = { path = "../../components/config" }
servo_url = { path = "../../components/url" }
embedder_traits = { path = "../../components/shared/embedder" }
compositing_traits = { path = "../../components/shared/compositing" }
webrender_api = { workspace = true }
surfman = { workspace = true }
winit = { workspace = true }
euclid = { workspace = true }
```

#### 1.2 Create Window Module
```rust
// src/window.rs
use winit::event_loop::EventLoop;
use winit::window::WindowBuilder;
use servo::Servo;
use crate::config::AppConfig;

pub struct ServoWindow {
    servo: Servo,
    // Window handle and state
}

impl ServoWindow {
    pub fn new(config: &AppConfig) -> Result<Self, WindowError> {
        // 1. Create winit event loop and window
        // 2. Initialize Servo with window
        // 3. Navigate to backend URL
        // 4. Configure window (title, size, no chrome)
    }

    pub fn run(self) {
        // Run event loop, handle input, render
    }
}
```

#### 1.3 Key Integration Points

**File: `src/window.rs`**
```rust
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use servo::{Servo, ServoBuilder};
use servo_url::ServoUrl;
use crate::config::AppConfig;

pub struct ServoWindow {
    event_loop: EventLoop<()>,
    servo: Servo,
}

impl ServoWindow {
    pub fn new(config: &AppConfig) -> Result<Self, WindowError> {
        let event_loop = EventLoop::new()?;

        // Create window without browser chrome
        let window = WindowBuilder::new()
            .with_title(config.window_title())
            .with_inner_size(winit::dpi::LogicalSize::new(
                config.window.width,
                config.window.height
            ))
            .with_decorations(true)  // OS decorations only
            .build(&event_loop)?;

        // Initialize Servo
        let servo = ServoBuilder::new()
            .with_window(window)
            .build()?;

        // Navigate to backend URL
        let url = ServoUrl::parse(&config.backend_url())?;
        servo.navigate(url);

        Ok(Self { event_loop, servo })
    }

    pub fn run(self) -> ! {
        let mut servo = self.servo;

        self.event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;

            match event {
                Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                    *control_flow = ControlFlow::Exit;
                }
                Event::WindowEvent { event, .. } => {
                    servo.handle_window_event(event);
                }
                Event::MainEventsCleared => {
                    servo.present();
                }
                _ => {}
            }
        })
    }
}
```

#### 1.4 Update Main Entry Point
```rust
// src/main.rs - Updated
use servoapp::{AppConfig, BackendProcess, ServoWindow};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let config_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "app.toml".to_string());

    let config = AppConfig::from_file(&config_path)?;
    config.validate()?;

    println!("Starting {}...", config.app.name);

    // Start backend
    let mut backend = BackendProcess::spawn(&config.backend)?;
    backend.wait_for_socket(std::time::Duration::from_secs(10))?;

    // Setup cleanup on Ctrl+C
    let backend_for_signal = backend.clone();
    ctrlc::set_handler(move || {
        backend_for_signal.kill();
        std::process::exit(0);
    })?;

    // Launch Servo window (CRITICAL NEW CODE)
    let window = ServoWindow::new(&config)?;
    window.run();  // Blocks until window closes

    // Cleanup
    backend.kill()?;
    Ok(())
}
```

#### 1.5 Success Criteria
- [ ] `cargo build -p servoapp` compiles with Servo deps
- [ ] Window opens with correct title and dimensions
- [ ] Backend content renders in window
- [ ] No URL bar or browser chrome
- [ ] Clean shutdown on window close
- [ ] Ctrl+C terminates both window and backend

---

### Phase 2: Core Features Enhancement
**Duration: 2-3 days**
**Goal: Add health checks, auto-restart, and robustness**

#### 2.1 Health Check Monitoring
```rust
// src/health.rs
use std::time::Duration;
use tokio::time::interval;

pub struct HealthChecker {
    endpoint: String,
    socket_path: String,
    interval: Duration,
}

impl HealthChecker {
    pub async fn start(&self) -> tokio::task::JoinHandle<()> {
        let endpoint = self.endpoint.clone();
        let socket = self.socket_path.clone();
        let interval_duration = self.interval;

        tokio::spawn(async move {
            let mut interval = interval(interval_duration);
            loop {
                interval.tick().await;
                if !check_health(&socket, &endpoint).await {
                    log::warn!("Health check failed for {}", endpoint);
                    // Trigger restart or notification
                }
            }
        })
    }
}

async fn check_health(socket: &str, endpoint: &str) -> bool {
    // Use hyper with Unix socket connector
    // GET request to health endpoint
    // Return true if 200 OK
    true
}
```

#### 2.2 Auto-restart Logic
```rust
// src/process.rs - Add to BackendProcess
impl BackendProcess {
    pub fn restart(&mut self) -> Result<(), ProcessError> {
        log::info!("Restarting backend process...");
        self.kill()?;
        std::thread::sleep(Duration::from_millis(500));
        *self = Self::spawn(&self.config)?;
        self.wait_for_socket(Duration::from_secs(10))?;
        Ok(())
    }
}
```

#### 2.3 Environment File Loading
```rust
// src/config.rs - Add to AppConfig
impl AppConfig {
    pub fn load_env_file(&self) -> Result<(), ConfigError> {
        if let Some(env_file) = &self.backend.env_file {
            dotenvy::from_path(env_file)?;
        }
        Ok(())
    }
}
```

#### 2.4 Success Criteria
- [ ] Health checks run at configured interval
- [ ] Failed health checks trigger auto-restart (if enabled)
- [ ] Environment variables loaded from .env file
- [ ] Graceful degradation on repeated failures

---

### Phase 3: Native Bridge APIs
**Duration: 3-4 days**
**Goal: Enable JavaScript to access native OS features**

#### 3.1 Native Bridge Architecture
```
┌─────────────────┐     IPC      ┌──────────────┐
│  JavaScript     │ ──────────→  │  Rust Bridge │
│  window.servoApp│              │  (Native)    │
└─────────────────┘              └──────────────┘
         ↓                              ↓
   servoApp.showOpenDialog()    rfd::FileDialog::pick_file()
```

#### 3.2 Bridge Implementation
```rust
// src/bridge.rs
use rfd::FileDialog;
use notify_rust::Notification;
use arboard::Clipboard;
use serde::{Deserialize, Serialize};

pub struct NativeBridge {
    clipboard: Clipboard,
}

impl NativeBridge {
    pub fn new() -> Self {
        Self {
            clipboard: Clipboard::new().unwrap(),
        }
    }

    pub fn handle(&mut self, method: &str, params: serde_json::Value) -> serde_json::Value {
        match method {
            "showOpenDialog" => self.show_open_dialog(params),
            "showSaveDialog" => self.show_save_dialog(params),
            "showNotification" => self.show_notification(params),
            "readClipboard" => self.read_clipboard(),
            "writeClipboard" => self.write_clipboard(params),
            "getAppInfo" => self.get_app_info(),
            "quit" => self.quit(),
            _ => json!({"error": "Unknown method"})
        }
    }

    fn show_open_dialog(&self, params: serde_json::Value) -> serde_json::Value {
        let mut dialog = FileDialog::new();

        if let Some(title) = params["title"].as_str() {
            dialog = dialog.set_title(title);
        }

        if let Some(filters) = params["filters"].as_array() {
            for filter in filters {
                let name = filter["name"].as_str().unwrap_or("Files");
                let exts: Vec<&str> = filter["extensions"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
                    .unwrap_or_default();
                dialog = dialog.add_filter(name, &exts);
            }
        }

        match dialog.pick_file() {
            Some(path) => json!({
                "cancelled": false,
                "path": path.to_string_lossy()
            }),
            None => json!({
                "cancelled": true,
                "path": null
            })
        }
    }

    fn show_notification(&self, params: serde_json::Value) -> serde_json::Value {
        let title = params["title"].as_str().unwrap_or("Notification");
        let body = params["body"].as_str().unwrap_or("");

        match Notification::new()
            .summary(title)
            .body(body)
            .show()
        {
            Ok(_) => json!({"success": true}),
            Err(e) => json!({"success": false, "error": e.to_string()})
        }
    }

    fn read_clipboard(&mut self) -> serde_json::Value {
        match self.clipboard.get_text() {
            Ok(text) => json!({"text": text}),
            Err(e) => json!({"error": e.to_string()})
        }
    }

    fn write_clipboard(&mut self, params: serde_json::Value) -> serde_json::Value {
        let text = params["text"].as_str().unwrap_or("");
        match self.clipboard.set_text(text) {
            Ok(_) => json!({"success": true}),
            Err(e) => json!({"success": false, "error": e.to_string()})
        }
    }
}
```

#### 3.3 JavaScript API Injection
```javascript
// Injected into all pages loaded by ServoApp
window.servoApp = {
    platform: '%PLATFORM%',
    version: '%VERSION%',

    async showOpenDialog(options = {}) {
        return await this._invoke('showOpenDialog', options);
    },

    async showSaveDialog(options = {}) {
        return await this._invoke('showSaveDialog', options);
    },

    async showNotification(title, body) {
        return await this._invoke('showNotification', { title, body });
    },

    async readClipboard() {
        return await this._invoke('readClipboard', {});
    },

    async writeClipboard(text) {
        return await this._invoke('writeClipboard', { text });
    },

    quit() {
        this._invoke('quit', {});
    },

    // Internal: communicate with Rust bridge
    async _invoke(method, params) {
        return new Promise((resolve, reject) => {
            window.__servoAppCallback__ = (result) => {
                if (result.error) reject(new Error(result.error));
                else resolve(result);
            };
            window.__servoAppBridge__(method, JSON.stringify(params));
        });
    }
};
```

#### 3.4 Additional Dependencies
```toml
# ports/servoapp/Cargo.toml
[dependencies]
rfd = "0.14"           # Native file dialogs
notify-rust = "4"      # System notifications
arboard = "3"          # Clipboard access
```

#### 3.5 Success Criteria
- [ ] `window.servoApp` available in all pages
- [ ] File open/save dialogs work
- [ ] System notifications appear
- [ ] Clipboard read/write functions
- [ ] App can quit programmatically

---

### Phase 4: Polish and Packaging
**Duration: 2-3 days**
**Goal: Production-ready builds and distribution**

#### 4.1 CLI Enhancement
```rust
// src/main.rs - Enhanced CLI
use clap::Parser;

#[derive(Parser)]
#[command(name = "servoapp")]
#[command(about = "Run desktop apps with Servo")]
struct Cli {
    /// Path to app.toml config file
    #[arg(default_value = "app.toml")]
    config: String,

    /// Enable developer tools
    #[arg(short, long)]
    dev: bool,

    /// Override window width
    #[arg(long)]
    width: Option<u32>,

    /// Override window height
    #[arg(long)]
    height: Option<u32>,
}
```

#### 4.2 Logging and Debugging
```rust
// Enhanced logging
env_logger::Builder::new()
    .filter_level(log::LevelFilter::Info)
    .filter_module("servoapp", log::LevelFilter::Debug)
    .init();
```

#### 4.3 Packaging Scripts
```bash
#!/bin/bash
# scripts/package-linux.sh
cargo build -p servoapp --release
mkdir -p dist/servoapp-linux
cp target/release/servoapp dist/servoapp-linux/
# Bundle resources, create AppImage, etc.
```

#### 4.4 Success Criteria
- [ ] Release builds optimize for size
- [ ] Clear error messages for users
- [ ] Logs help debug issues
- [ ] Package scripts for Linux/macOS/Windows

---

## Sprint Timeline

| Phase | Duration | Key Deliverable |
|-------|----------|-----------------|
| Phase 1: Window Integration | 3-4 days | Servo window displays backend |
| Phase 2: Core Features | 2-3 days | Health checks, auto-restart |
| Phase 3: Native APIs | 3-4 days | File dialogs, notifications |
| Phase 4: Polish | 2-3 days | CLI, packaging, docs |
| **Total** | **10-14 days** | **Production MVP** |

---

## Technical Dependencies

### Required Servo Components
- `libservo` - Core browser engine
- `servo_config` - Configuration management
- `servo_url` - URL parsing with Unix socket support
- `embedder_traits` - Embedder interface definitions
- `compositing_traits` - Rendering pipeline
- `webrender_api` - GPU rendering
- `surfman` - Surface management
- `winit` - Window creation

### External Crates
- `toml` - Configuration parsing
- `serde` / `serde_json` - Serialization
- `tokio` - Async runtime
- `rfd` - Native file dialogs
- `notify-rust` - System notifications
- `arboard` - Clipboard
- `clap` - CLI argument parsing
- `env_logger` - Logging

---

## Example Usage

After implementation, developers will use ServoApp like this:

```bash
# Build ServoApp
cargo build -p servoapp --release

# Run Flask example
cd ports/servoapp/examples/hello-flask
../../target/release/servoapp app.toml

# Run with dev tools
servoapp app.toml --dev

# Custom window size
servoapp app.toml --width 1200 --height 800
```

---

## Testing Strategy

### Unit Tests
- Config parsing edge cases
- Process lifecycle management
- Native bridge methods

### Integration Tests
- Full app launch with test backend
- Window creation and navigation
- Native API round-trips

### Manual Testing
- All example apps (Flask, PHP, Notes)
- Native dialogs on each platform
- Performance under load

---

## Future Enhancements (Post-MVP)

1. **Hot Reload** - Watch backend files, auto-restart
2. **Multi-Window** - Support multiple windows per app
3. **System Tray** - Background apps with tray icons
4. **Frameless Windows** - Custom title bars
5. **Auto-Update** - Built-in update mechanism
6. **IPC Channels** - Direct Rust↔JS without HTTP
7. **DevTools** - Integrated debugging panel
8. **Plugin System** - Extensible native capabilities

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Servo API changes | Pin to specific Servo commit, document API |
| Platform differences | Abstract platform code, test on all targets |
| Performance issues | Profile early, optimize hot paths |
| Web compatibility | Document supported features, test thoroughly |

---

## Conclusion

ServoApp is positioned to become a lightweight, language-agnostic alternative to Electron. The foundation (config, process management) is solid. The critical next step is **Phase 1: Servo Window Integration**, which will unlock all subsequent features.

Priority order:
1. **Window Integration** - Without this, nothing else matters
2. **Native APIs** - Key differentiator for desktop apps
3. **Health/Restart** - Production reliability
4. **Packaging** - Distribution to end users
