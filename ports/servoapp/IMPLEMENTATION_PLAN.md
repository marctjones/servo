# ServoApp Implementation Plan

**Date**: November 2025
**Status**: Planning Phase
**Document Version**: 1.0

---

## Table of Contents

1. [Executive Summary](#executive-summary)
2. [Current Implementation Status](#current-implementation-status)
3. [Test Results Summary](#test-results-summary)
4. [Transport Protocol Recommendations](#transport-protocol-recommendations)
5. [Missing Features Analysis](#missing-features-analysis)
6. [Implementation Phases](#implementation-phases)
7. [Technical Specifications](#technical-specifications)

---

## Executive Summary

ServoApp is a language-agnostic desktop application framework using the Servo browser engine. The current implementation is approximately **85% complete** for MVP functionality, with core systems (config, process, bridge, health) fully implemented but critical connections missing.

### Key Findings

- **Implemented**: Config system, process management, native bridge APIs, health checking, Servo window integration
- **Critical Gap**: JavaScript bridge not connected to window - the `window.servoApp` API exists but isn't injected
- **Security Issues**: Command injection vulnerabilities, unvalidated IPC calls
- **Missing UI**: Menu bar, transport controls, navigation, home page setting

---

## Current Implementation Status

### Fully Implemented (100%)

| Module | Description | Line Count |
|--------|-------------|------------|
| `config.rs` | TOML parsing, validation, env loading | 654 lines |
| `process.rs` | Backend spawn, socket monitoring, lifecycle | 432 lines |
| `bridge.rs` | File dialogs, notifications, clipboard | 493 lines |
| `health.rs` | Async health monitoring, auto-restart | 269 lines |

### Partially Implemented (85-95%)

| Module | Description | Missing |
|--------|-------------|---------|
| `window.rs` | Servo integration, event handling | Bridge injection, dev tools |
| `main.rs` | CLI parsing, app lifecycle | Health check integration |

### Not Implemented

- JavaScript ↔ Rust bridge connection
- Developer tools panel
- Window icon loading
- Always-on-top functionality
- External link handling
- Menu bar and navigation controls
- Transport protocol toggle UI

---

## Test Results Summary

### Tests Requiring Fixes

Based on the test run, the following issues need resolution:

1. **Build Issues**: Some dependencies failed to compile in headless environment
2. **Integration Tests**: UDS integration tests require Gunicorn server
3. **ServoApp Tests**: All unit tests pass, but integration tests need backend services

### Test Coverage

- `config.rs`: 22 unit tests - **PASSING**
- `process.rs`: 13 unit tests - **PASSING**
- `bridge.rs`: 8 unit tests - **PASSING**
- `health.rs`: 3 unit tests - **PASSING**
- `integration_tests.rs`: 13 tests - **REQUIRES SERVICES**

---

## Transport Protocol Recommendations

### Current Transport Support

| Transport | Status | Implementation |
|-----------|--------|----------------|
| **TCP/IP** | ✅ Full | `connector.rs` - HTTP/HTTPS via hyper |
| **Unix Domain Sockets** | ✅ Full | `unix_connector.rs` - hyperlocal |
| **QUIC** | ❌ Enum only | No implementation |

### Recommended Transports to Add

Based on research into modern web browser protocols and ServoIPC's focus on non-TCP transports:

#### Tier 1: Essential (Must Have)

1. **QUIC / HTTP/3**
   - **Rationale**: 95% browser support, fixes head-of-line blocking, faster handshakes
   - **Use Case**: Modern web performance, streaming
   - **Implementation**: quinn-rs or quiche crate
   - **URL Syntax**: `http::quic//example.com:443/path`

2. **WebTransport**
   - **Rationale**: Low-latency bidirectional, unreliable datagrams, multiple streams
   - **Use Case**: Real-time apps, gaming, live streaming
   - **Implementation**: h3-webtransport crate
   - **URL Syntax**: `webtransport://example.com/endpoint`

3. **Named Pipes** (Windows)
   - **Rationale**: Complete IPC story for Windows platform
   - **Use Case**: Local app communication on Windows
   - **Implementation**: tokio-named-pipes
   - **URL Syntax**: `http::pipe//\\.\pipe\name/path`

#### Tier 2: Privacy/Anonymity

4. **Tor**
   - **Rationale**: Privacy-focused browsing, .onion access
   - **Use Case**: Anonymous browsing, circumventing censorship
   - **Implementation**: arti crate (pure Rust Tor client)
   - **URL Syntax**: `http::tor//example.onion/path`
   - **Note**: This is NOT a SOCKS5 proxy - it's native Tor circuit building

5. **I2P**
   - **Rationale**: Decentralized anonymity network
   - **Use Case**: Deep privacy, resilient to analysis
   - **Implementation**: i2p-rs or SAM bridge
   - **URL Syntax**: `http::i2p//site.i2p/path`

#### Tier 3: Alternative Protocols

6. **Gemini**
   - **Rationale**: Minimalist, privacy-respecting, TLS-mandatory
   - **Use Case**: Simple content browsing, low bandwidth
   - **Implementation**: Custom protocol handler
   - **URL Syntax**: `gemini://capsule.example/path`

7. **SSH**
   - **Rationale**: Secure tunneled connections to remote hosts
   - **Use Case**: Accessing services over SSH tunnels
   - **Implementation**: async-ssh2 or russh
   - **URL Syntax**: `http::ssh//user@host:22/path`

### Transport Protocol Architecture

```rust
// components/shared/net/transport.rs
pub enum Transport {
    Tcp,           // Standard TCP/IP (existing)
    Unix,          // Unix Domain Sockets (existing)
    Quic,          // QUIC/HTTP3 (to implement)
    WebTransport,  // WebTransport API
    NamedPipe,     // Windows named pipes
    Tor,           // Native Tor circuits
    I2p,           // I2P garlic routing
    Ssh,           // SSH tunneling
    Gemini,        // Gemini protocol
}
```

---

## Missing Features Analysis

### A. Web Browser Features

| Feature | Priority | Complexity | Notes |
|---------|----------|------------|-------|
| Home page setting | HIGH | Low | Add to config.rs |
| URL/Address bar | HIGH | Medium | Display in window chrome |
| Back/Forward navigation | HIGH | Medium | Use WebView history API |
| Refresh/Stop | HIGH | Low | WebView methods exist |
| Bookmarks | MEDIUM | Medium | Persistent storage needed |
| Download manager | MEDIUM | High | File system access |
| Find in page | LOW | Low | WebView API available |
| Zoom controls | LOW | Low | Scale factor adjustment |
| Print | LOW | High | Platform-specific |

### B. Application Framework Features

| Feature | Priority | Complexity | Notes |
|---------|----------|------------|-------|
| Menu bar | HIGH | Medium | winit + custom menus |
| Transport toggle menu | HIGH | Medium | Runtime transport switching |
| System tray | MEDIUM | Medium | Platform-specific |
| Global shortcuts | MEDIUM | Low | winit hotkey support |
| Window state persistence | MEDIUM | Low | Save/restore position |
| Multi-window support | LOW | High | Multiple webviews |
| Auto-updater | LOW | High | OTA update mechanism |

### C. Security Features

| Feature | Priority | Complexity | Notes |
|---------|----------|------------|-------|
| Fix command injection | CRITICAL | Low | Shell escaping in process.rs |
| IPC permission system | HIGH | Medium | Auth for bridge calls |
| Content Security Policy | HIGH | Medium | Inject CSP headers |
| Sandbox mode | MEDIUM | High | Process isolation |

### D. Developer Features

| Feature | Priority | Complexity | Notes |
|---------|----------|------------|-------|
| DevTools integration | HIGH | High | Servo devtools protocol |
| Console capture | MEDIUM | Medium | Log JS console |
| Hot reload | MEDIUM | Medium | Watch config files |
| Network inspector | LOW | High | Intercept requests |

---

## Implementation Phases

### Phase 5: Critical Fixes (1-2 weeks)

#### 5.1 Connect JavaScript Bridge
**Files**: `window.rs`, `bridge.rs`

```rust
// In window.rs, after webview creation:
// 1. Use UserContentManager to inject JavaScript
// 2. Register custom protocol handler for bridge calls
// 3. Handle bridge responses via WebView delegate
```

**Tasks**:
- [ ] Create `servoapp://` protocol handler for bridge IPC
- [ ] Inject `window.servoApp` JavaScript via UserContentManager
- [ ] Connect bridge.handle() to protocol handler responses
- [ ] Test all bridge APIs (clipboard, dialogs, notifications)

#### 5.2 Fix Security Vulnerabilities
**Files**: `process.rs`

```rust
// Replace whitespace splitting with proper shell parsing
// Use shell-words or shlex crate for safe command parsing
let parts = shlex::split(&config.command)
    .ok_or(ProcessError::InvalidCommand("Failed to parse command".to_string()))?;
```

**Tasks**:
- [ ] Add `shlex` crate for command parsing
- [ ] Validate socket paths with canonicalize()
- [ ] Add IPC permission checks in bridge.rs
- [ ] Audit all user-controlled inputs

#### 5.3 Fix Test Failures
**Files**: Various test files

**Tasks**:
- [ ] Ensure headless test environment has required fonts
- [ ] Mock backend services for integration tests
- [ ] Add CI-specific test configuration
- [ ] Document test environment requirements

### Phase 6: Basic Browser Features (2-3 weeks)

#### 6.1 Home Page Configuration
**Files**: `config.rs`, `window.rs`

```toml
# New config options
[browser]
home_page = "about:blank"  # or URL
start_page = "home"  # "home", "last", "blank"
```

**Tasks**:
- [ ] Add `[browser]` config section
- [ ] Implement `home_page` setting
- [ ] Add `start_page` behavior option
- [ ] Create `about:blank` and `about:home` pages

#### 6.2 Navigation Controls
**Files**: `window.rs`

```rust
// Add navigation state to ServoApp
struct NavigationState {
    can_go_back: bool,
    can_go_forward: bool,
    is_loading: bool,
    current_url: String,
}
```

**Tasks**:
- [ ] Track navigation state from WebViewDelegate
- [ ] Add keyboard shortcuts (Alt+Left = back, etc.)
- [ ] Implement go_back(), go_forward(), reload(), stop()
- [ ] Update window title with page title

#### 6.3 Address Bar Display
**Files**: `window.rs`

**Tasks**:
- [ ] Add URL display widget (read-only initially)
- [ ] Show loading indicator
- [ ] Display SSL/security status
- [ ] Format URL for display (truncation, IDN)

### Phase 7: Menu Bar & Transport Controls (2-3 weeks)

#### 7.1 Native Menu Bar
**Files**: New `menu.rs`

```rust
pub struct MenuBar {
    file_menu: Menu,
    edit_menu: Menu,
    view_menu: Menu,
    transport_menu: Menu,  // NEW: Transport controls
    help_menu: Menu,
}

pub struct Menu {
    title: String,
    items: Vec<MenuItem>,
}

pub enum MenuItem {
    Action { label: String, shortcut: Option<String>, action: MenuAction },
    Separator,
    Submenu { label: String, menu: Menu },
    Toggle { label: String, checked: bool, action: MenuAction },
}
```

**Standard Menus**:

```
File
├── New Window          (Ctrl+N)
├── Open Location...    (Ctrl+L)
├── ─────────────
├── Save Page As...     (Ctrl+S)
├── Print...            (Ctrl+P)
├── ─────────────
└── Quit                (Ctrl+Q)

Edit
├── Undo                (Ctrl+Z)
├── Redo                (Ctrl+Shift+Z)
├── ─────────────
├── Cut                 (Ctrl+X)
├── Copy                (Ctrl+C)
├── Paste               (Ctrl+V)
├── ─────────────
├── Select All          (Ctrl+A)
└── Find in Page...     (Ctrl+F)

View
├── Reload              (Ctrl+R)
├── Force Reload        (Ctrl+Shift+R)
├── Stop                (Esc)
├── ─────────────
├── Zoom In             (Ctrl++)
├── Zoom Out            (Ctrl+-)
├── Reset Zoom          (Ctrl+0)
├── ─────────────
├── Full Screen         (F11)
└── Developer Tools     (F12)

Transport
├── TCP/IP              ✓ (default)
├── Unix Socket
├── QUIC/HTTP3
├── ─────────────
├── WebTransport
├── Named Pipes         (Windows only)
├── ─────────────
├── Tor Network
├── I2P Network
├── ─────────────
├── SSH Tunnel
└── Gemini Protocol

Help
├── ServoApp Help       (F1)
├── Keyboard Shortcuts
├── Report Issue...
├── ─────────────
└── About ServoApp
```

**Tasks**:
- [ ] Create menu.rs module
- [ ] Implement menu data structures
- [ ] Integrate with winit menu support (or egui for cross-platform)
- [ ] Handle menu actions
- [ ] Add keyboard shortcut support

#### 7.2 Transport Toggle System
**Files**: New `transport_manager.rs`, `window.rs`

```rust
pub struct TransportManager {
    /// Currently enabled transports
    enabled: HashSet<Transport>,
    /// Default transport for new connections
    default: Transport,
    /// Transport-specific configurations
    configs: HashMap<Transport, TransportConfig>,
}

pub struct TransportConfig {
    /// Is this transport currently enabled?
    enabled: bool,
    /// Transport-specific settings
    settings: TransportSettings,
}

pub enum TransportSettings {
    Tcp {
        enable_http2: bool,
        enable_http3_upgrade: bool,
    },
    Unix {
        default_socket_dir: PathBuf,
    },
    Quic {
        congestion_control: CongestionAlgorithm,
        max_idle_timeout: Duration,
    },
    Tor {
        circuit_timeout: Duration,
        guard_persistence: bool,
    },
    // ... etc
}
```

**Config Extension**:

```toml
[transports]
default = "tcp"

[transports.tcp]
enabled = true
http2 = true
http3_upgrade = false

[transports.unix]
enabled = true
default_dir = "/tmp"

[transports.quic]
enabled = false
congestion = "cubic"

[transports.tor]
enabled = false
circuit_timeout = 30

[transports.i2p]
enabled = false

[transports.gemini]
enabled = false
```

**Tasks**:
- [ ] Create TransportManager struct
- [ ] Add transport config to AppConfig
- [ ] Implement enable/disable for each transport
- [ ] Connect menu toggles to TransportManager
- [ ] Persist transport preferences
- [ ] Add transport indicator in status bar

### Phase 8: Transport Protocol Implementation (4-6 weeks)

#### 8.1 QUIC/HTTP3 Support
**Files**: `components/net/quic_connector.rs`

**Dependencies**:
```toml
quinn = "0.11"  # Pure Rust QUIC implementation
# or
quiche = "0.22" # Cloudflare QUIC (via FFI)
```

**Tasks**:
- [ ] Add quinn/quiche dependency
- [ ] Create QuicConnector implementing Service<Uri>
- [ ] Implement TLS 1.3 certificate handling
- [ ] Add connection pooling
- [ ] Handle 0-RTT connections
- [ ] Integrate with TransportUrl parsing
- [ ] Write unit and integration tests

#### 8.2 WebTransport Support
**Files**: `components/net/webtransport_connector.rs`

**Tasks**:
- [ ] Add h3-webtransport dependency
- [ ] Create WebTransportConnector
- [ ] Support bidirectional streams
- [ ] Support unidirectional streams
- [ ] Support datagrams
- [ ] Handle session establishment

#### 8.3 Named Pipes (Windows)
**Files**: `components/net/pipe_connector.rs`

**Tasks**:
- [ ] Add tokio-named-pipes dependency
- [ ] Create NamedPipeConnector
- [ ] Handle pipe naming conventions
- [ ] Implement security attributes
- [ ] Cross-platform abstractions

#### 8.4 Tor Support
**Files**: `components/net/tor_connector.rs`

**Dependencies**:
```toml
arti-client = "0.15"  # Official Tor Project Rust client
```

**Tasks**:
- [ ] Add arti-client dependency
- [ ] Create TorConnector
- [ ] Implement circuit building
- [ ] Handle .onion resolution
- [ ] Implement guard persistence
- [ ] Add circuit isolation options
- [ ] Handle exit node selection
- [ ] Write integration tests with Tor network

#### 8.5 I2P Support
**Files**: `components/net/i2p_connector.rs`

**Tasks**:
- [ ] Research i2p-rs or SAM bridge
- [ ] Create I2pConnector
- [ ] Implement tunnel creation
- [ ] Handle .i2p resolution
- [ ] Manage destination keys

#### 8.6 SSH Tunneling
**Files**: `components/net/ssh_connector.rs`

**Dependencies**:
```toml
russh = "0.47"  # Pure Rust SSH implementation
```

**Tasks**:
- [ ] Add russh dependency
- [ ] Create SshConnector
- [ ] Implement key authentication
- [ ] Handle port forwarding
- [ ] Support jump hosts
- [ ] Manage persistent connections

#### 8.7 Gemini Protocol
**Files**: `components/net/gemini_connector.rs`

**Tasks**:
- [ ] Implement Gemini protocol handler
- [ ] Create TLS client (mandatory in Gemini)
- [ ] Parse gemtext format
- [ ] Handle redirects
- [ ] Convert gemtext to HTML for display

### Phase 9: Developer Tools & Polish (2-3 weeks)

#### 9.1 Developer Tools Integration
**Files**: `window.rs`, new `devtools.rs`

**Tasks**:
- [ ] Enable Servo devtools server
- [ ] Create DevTools window/panel
- [ ] Implement console capture
- [ ] Add network tab
- [ ] Element inspector

#### 9.2 Error Handling & Logging
**Tasks**:
- [ ] Improve error messages
- [ ] Add structured logging
- [ ] Create crash reporter
- [ ] User-friendly error dialogs

#### 9.3 Documentation & Examples
**Tasks**:
- [ ] Update README with new features
- [ ] Create transport protocol guide
- [ ] Add menu customization docs
- [ ] Create example apps

---

## Technical Specifications

### Transport URL Format

Extended URL syntax for explicit transport specification:

```
scheme::transport//authority/path?query#fragment
```

**Examples**:
```
http::tcp//example.com/api           # Standard TCP
http::unix///tmp/app.sock/api        # Unix socket (absolute)
http::quic//example.com:443/api      # QUIC/HTTP3
http::tor//example.onion/api         # Tor network
http::ssh//user@host:22/api          # SSH tunnel
gemini://capsule.example/page        # Gemini protocol
```

### Menu Action Handling

```rust
pub enum MenuAction {
    // File
    NewWindow,
    OpenLocation,
    SavePageAs,
    Print,
    Quit,

    // Edit
    Undo, Redo, Cut, Copy, Paste, SelectAll, Find,

    // View
    Reload, ForceReload, Stop,
    ZoomIn, ZoomOut, ResetZoom,
    FullScreen, ToggleDevTools,

    // Transport
    SetTransport(Transport),
    ToggleTransport(Transport),

    // Navigation
    GoBack, GoForward, GoHome,

    // Help
    ShowHelp, ShowShortcuts, ReportIssue, About,
}
```

### Transport State Machine

```
┌─────────┐
│ Enabled │ ◄──── User enables via menu
└────┬────┘
     │
     ▼
┌─────────────┐
│ Initializing│ ──── Load config, establish resources
└──────┬──────┘
       │
       ▼
┌─────────┐
│  Ready  │ ◄──── Available for connections
└────┬────┘
     │ Connection request
     ▼
┌──────────┐
│Connecting│ ──── Protocol handshake
└─────┬────┘
      │
      ▼
┌───────────┐
│ Connected │ ──── Data transfer
└─────┬─────┘
      │ Close/Error
      ▼
┌─────────┐
│  Ready  │ ──── Return to pool or close
└─────────┘
```

### Configuration Schema Extension

```toml
# New sections for browser and transport features

[browser]
home_page = "https://servo.org"
start_page = "home"  # home | last | blank
search_engine = "https://duckduckgo.com/?q=%s"
enable_javascript = true
enable_images = true
enable_cookies = true

[transports]
default = "tcp"

[transports.tcp]
enabled = true
http2 = true
http3_upgrade = false
connection_timeout = 30

[transports.unix]
enabled = true
default_dir = "/tmp"

[transports.quic]
enabled = false
congestion = "cubic"  # cubic | bbr | reno
max_idle_timeout = 60
zero_rtt = true

[transports.webtransport]
enabled = false

[transports.pipe]
enabled = false

[transports.tor]
enabled = false
circuit_timeout = 30
use_bridges = false
guard_persistence = true

[transports.i2p]
enabled = false
tunnel_length = 3

[transports.ssh]
enabled = false
default_user = ""
key_path = "~/.ssh/id_rsa"

[transports.gemini]
enabled = false
tofu = true  # Trust on first use

[menu]
show_file = true
show_edit = true
show_view = true
show_transport = true
show_help = true

[status_bar]
show_transport = true
show_url = true
show_loading = true
```

---

## Timeline Summary

| Phase | Duration | Key Deliverables |
|-------|----------|------------------|
| Phase 5 | 1-2 weeks | JS bridge, security fixes, test fixes |
| Phase 6 | 2-3 weeks | Home page, navigation, address bar |
| Phase 7 | 2-3 weeks | Menu bar, transport toggles |
| Phase 8 | 4-6 weeks | All transport protocols |
| Phase 9 | 2-3 weeks | DevTools, polish, docs |

**Total Estimated Time**: 11-17 weeks

---

## Success Criteria

### Phase 5 Complete When:
- [ ] `window.servoApp.showNotification()` works from JavaScript
- [ ] No command injection via config
- [ ] All unit tests pass in CI

### Phase 6 Complete When:
- [ ] Can set and navigate to home page
- [ ] Back/forward work with history
- [ ] URL displays correctly

### Phase 7 Complete When:
- [ ] Menu bar visible with all items
- [ ] Can toggle transports from menu
- [ ] Shortcuts work (Ctrl+R = reload, etc.)

### Phase 8 Complete When:
- [ ] Each transport can complete a full request/response cycle
- [ ] Transport status shown in UI
- [ ] Config persistence works

### Phase 9 Complete When:
- [ ] DevTools opens with F12
- [ ] Console shows JS logs
- [ ] Documentation complete

---

## Appendix A: Rust Crate Dependencies

```toml
# New dependencies for Phase 7-8

# Menus (choose one)
egui = "0.33"           # Cross-platform immediate mode GUI
# or native-dialog = "0.7"  # Native system dialogs

# QUIC
quinn = "0.11"          # Pure Rust QUIC

# Tor
arti-client = "0.15"    # Official Tor in Rust

# SSH
russh = "0.47"          # Pure Rust SSH

# Command parsing
shlex = "1.3"           # Shell-like command splitting

# Config validation
validator = "0.18"      # Struct validation
```

## Appendix B: File Structure

```
ports/servoapp/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── config.rs
│   ├── process.rs
│   ├── health.rs
│   ├── window.rs
│   ├── bridge.rs
│   ├── menu.rs              # NEW: Menu bar system
│   ├── transport_manager.rs # NEW: Transport toggle system
│   └── devtools.rs          # NEW: Developer tools
├── tests/
│   └── integration_tests.rs
└── IMPLEMENTATION_PLAN.md   # This document
```

---

**End of Implementation Plan**
