# ServoApp & ServoIPC Implementation Plan

**Date**: November 2025
**Status**: Planning Phase
**Document Version**: 2.0

---

## Table of Contents

1. [Executive Summary](#executive-summary)
2. [Application Distinction](#application-distinction)
3. [Prioritized Feature Matrix](#prioritized-feature-matrix)
4. [High Priority Implementation Details](#high-priority-implementation-details)
5. [Transport Protocol Recommendations (ServoIPC)](#transport-protocol-recommendations-servoipc)
6. [Technical Specifications](#technical-specifications)

---

## Executive Summary

This plan covers two distinct applications:
- **ServoApp**: Desktop application framework for backend apps over UDS only
- **ServoIPC**: Full-featured web browser with transport protocol controls

### Key Findings

- ServoApp is **85% complete** for MVP but missing critical JS bridge connection
- ServoIPC needs daily driver features (tabs, bookmarks, history, etc.)
- Security vulnerabilities need immediate attention

---

## Application Distinction

### ServoApp (Backend UI Framework)

**Purpose**: Render web UI for a backend application running over Unix Domain Sockets. NOT a general web browser.

**Key Behaviors**:
- Only connects to local backend via UDS
- External links open in system browser (NOT in ServoApp)
- No need for transport toggle buttons (UDS only)
- Simple, focused interface

### ServoIPC (Full Web Browser)

**Purpose**: Feature-rich web browser with control over transport protocols (TCP, QUIC, Tor, etc.)

**Key Behaviors**:
- Full web browsing capabilities
- Transport protocol selection via menu
- Domain filtering / URL allowlists
- Daily driver features (tabs, bookmarks, history)

---

## Prioritized Feature Matrix

### Effort Score Legend
- **1** = Very Easy (< 1 day)
- **2** = Easy (1-3 days)
- **3** = Medium (1 week)
- **4** = Hard (2-3 weeks)
- **5** = Very Hard (4+ weeks)

### Priority Score Legend
- **P1** = Critical (must have for usable app)
- **P2** = High (important for daily use)
- **P3** = Medium (nice to have)
- **P4** = Low (future enhancement)

---

### ServoApp Features (UDS Backend UI)

| Feature | Effort | Ease | User Importance | Daily Use | Priority | Notes |
|---------|--------|------|-----------------|-----------|----------|-------|
| **Connect JS Bridge** | 3 | Medium | CRITICAL | CRITICAL | **P1** | Core functionality broken without this |
| **Fix Command Injection** | 1 | Easy | CRITICAL | HIGH | **P1** | Security vulnerability |
| **External Link → System Browser** | 2 | Easy | HIGH | HIGH | **P1** | Core ServoApp behavior |
| **Fix Test Failures** | 2 | Easy | HIGH | MEDIUM | **P1** | CI/CD requirement |
| **Home Page Setting** | 1 | Easy | MEDIUM | MEDIUM | **P2** | Config already exists |
| **Back/Forward/Refresh** | 2 | Easy | MEDIUM | HIGH | **P2** | Basic navigation |
| **Window Title from Page** | 1 | Easy | LOW | MEDIUM | **P2** | Polish feature |
| **DevTools Toggle (F12)** | 3 | Medium | MEDIUM | HIGH | **P2** | Developer need |
| **Health Check Integration** | 2 | Easy | MEDIUM | MEDIUM | **P3** | Auto-restart on backend fail |
| **Window Icon Loading** | 1 | Easy | LOW | LOW | **P3** | Polish feature |
| **Always-on-top** | 1 | Easy | LOW | LOW | **P4** | Niche use case |
| **Simple Menu Bar** | 2 | Easy | LOW | MEDIUM | **P3** | File/Edit/View/Help only |

**ServoApp Summary**:
- P1 (Critical): 4 features - ~8 days effort
- P2 (High): 4 features - ~7 days effort
- P3 (Medium): 3 features - ~5 days effort

---

### ServoIPC Features (Full Web Browser)

| Feature | Effort | Ease | User Importance | Daily Use | Priority | Notes |
|---------|--------|------|-----------------|-----------|----------|-------|
| **Domain/URL Filtering** | 3 | Medium | CRITICAL | HIGH | **P1** | User specifically requested |
| **Transport Toggle Menu** | 3 | Medium | CRITICAL | HIGH | **P1** | Core ServoIPC feature |
| **Menu Bar (full)** | 3 | Medium | HIGH | HIGH | **P1** | Navigation, View, Transport menus |
| **Tabs** | 4 | Hard | HIGH | CRITICAL | **P1** | Essential for daily use |
| **QUIC/HTTP3 Transport** | 4 | Hard | HIGH | MEDIUM | **P3** | Future enhancement |
| **Bookmarks** | 3 | Medium | HIGH | HIGH | **P2** | Daily driver essential |
| **Browser History** | 3 | Medium | HIGH | HIGH | **P2** | Daily driver essential |
| **Address Bar (editable)** | 3 | Medium | HIGH | CRITICAL | **P2** | Navigate to URLs |
| **Download Manager** | 3 | Medium | HIGH | HIGH | **P2** | File downloads |
| **Tor Transport** | 4 | Hard | HIGH | MEDIUM | **P2** | Privacy feature (user interest) |
| **Private Browsing** | 2 | Easy | MEDIUM | MEDIUM | **P2** | Privacy feature |
| **Find in Page** | 2 | Easy | MEDIUM | MEDIUM | **P3** | Ctrl+F |
| **Zoom Controls** | 1 | Easy | MEDIUM | MEDIUM | **P3** | Ctrl+/- |
| **I2P Transport** | 4 | Hard | MEDIUM | LOW | **P3** | Privacy feature |
| **WebTransport** | 4 | Hard | MEDIUM | LOW | **P3** | Future protocol |
| **SSH Tunneling** | 3 | Medium | MEDIUM | LOW | **P3** | Niche use case |
| **Gemini Protocol** | 3 | Medium | LOW | LOW | **P4** | Alternative web |
| **Password Manager** | 4 | Hard | MEDIUM | HIGH | **P3** | Complex, use external |
| **Cross-device Sync** | 5 | V.Hard | MEDIUM | MEDIUM | **P4** | Requires server infra |
| **Ad Blocker** | 4 | Hard | HIGH | HIGH | **P3** | Content filtering |
| **Extensions** | 5 | V.Hard | LOW | MEDIUM | **P4** | Plugin system |

**ServoIPC Summary**:
- P1 (Critical): 4 features - ~13 days effort
- P2 (High): 6 features - ~18 days effort
- P3 (Medium): 8 features - ~25 days effort (includes deprioritized QUIC)

---

## High Priority Implementation Details

### SERVOAPP P1 FEATURES

---

### SA-P1-1: Connect JavaScript Bridge
**Effort**: 3 (1 week) | **Files**: `window.rs`, `bridge.rs`

**Problem**: The `NativeBridge` and `SERVOAPP_JS` injection script exist but are never connected to the Servo WebView.

**Implementation Approach**:

1. **Create Custom Protocol Handler** (`servoapp://`)
   - Register protocol in Servo's protocol registry
   - Route `servoapp://bridge/method` calls to NativeBridge

2. **Inject JavaScript**
   - Use Servo's script injection capability on page load
   - Inject modified `SERVOAPP_JS` that uses fetch to `servoapp://`

3. **Handle Responses**
   - Return JSON from NativeBridge.handle()
   - Parse in JavaScript and resolve promises

**Code Locations**:
- `window.rs:379-409` - Servo initialization (add injection here)
- `bridge.rs:323-400` - JavaScript to inject
- Need new: protocol handler registration

---

### SA-P1-2: Fix Command Injection
**Effort**: 1 (< 1 day) | **Files**: `process.rs`

**Problem**: Line 44 splits command by whitespace, vulnerable to injection.

**Implementation**:
```rust
// Add to Cargo.toml
shlex = "1.3"

// In process.rs, replace:
let parts: Vec<&str> = config.command.split_whitespace().collect();

// With:
let parts = shlex::split(&config.command)
    .ok_or(ProcessError::InvalidCommand("Failed to parse command".to_string()))?;
let parts: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
```

---

### SA-P1-3: External Links → System Browser
**Effort**: 2 (1-3 days) | **Files**: `window.rs`, `config.rs`

**Problem**: Config has `external_links: "system_browser"` but no implementation.

**Implementation Approach**:

1. **Intercept Navigation**
   - In WebViewDelegate, check URL before navigation
   - Compare against allowed patterns (backend URL)

2. **Open External**
   - Use `open` crate to launch system browser
   - Block navigation in WebView

**Code**:
```rust
// In WebViewDelegate
fn request_navigation(&self, webview: WebView, url: &ServoUrl) -> bool {
    // Check if URL matches backend
    let backend_host = self.config.backend.socket_path.clone();

    if !is_internal_url(url, &backend_host) {
        // Open in system browser
        let _ = open::that(url.as_str());
        return false; // Block navigation
    }
    true // Allow navigation
}
```

---

### SA-P1-4: Fix Test Failures
**Effort**: 2 (1-3 days) | **Files**: Various test files

**Implementation**:
1. Add headless test configuration
2. Mock backend services for integration tests
3. Document CI environment requirements
4. Add test fixtures for UDS tests

---

### SERVOIPC P1 FEATURES

---

### SI-P1-1: Domain/URL Filtering
**Effort**: 3 (1 week) | **Files**: New `url_filter.rs`, `config.rs`, `window.rs`

**User Request**: "only browse Jira, anything else opens in external browser"

**Config Schema**:
```toml
[browser.url_filter]
enabled = true
mode = "allowlist"  # or "blocklist"
patterns = [
    "*.atlassian.net",
    "*.jira.com",
    "jira.mycompany.com",
]
# What to do with non-matching URLs
on_blocked = "system_browser"  # or "block", "warn"
```

**Implementation**:
```rust
pub struct UrlFilter {
    enabled: bool,
    mode: FilterMode,
    patterns: Vec<glob::Pattern>,
    on_blocked: BlockAction,
}

impl UrlFilter {
    pub fn should_allow(&self, url: &Url) -> FilterResult {
        if !self.enabled {
            return FilterResult::Allow;
        }

        let host = url.host_str().unwrap_or("");
        let matches = self.patterns.iter().any(|p| p.matches(host));

        match (self.mode, matches) {
            (FilterMode::Allowlist, true) => FilterResult::Allow,
            (FilterMode::Allowlist, false) => FilterResult::Blocked(self.on_blocked),
            (FilterMode::Blocklist, true) => FilterResult::Blocked(self.on_blocked),
            (FilterMode::Blocklist, false) => FilterResult::Allow,
        }
    }
}
```

---

### SI-P1-2: Transport Toggle Menu
**Effort**: 3 (1 week) | **Files**: New `menu.rs`, `transport_manager.rs`

**Menu Structure**:
```
Transport
├──   TCP/IP          (toggle, default enabled)
├──   Unix Sockets    (toggle, enabled on Unix)
├── ─────────────
├──   QUIC/HTTP3      (not yet available)
├──   Tor Network     (not yet available)
├──   I2P Network     (not yet available)
├──   SSH Tunnel      (not yet available)
└──   Gemini Protocol (not yet available)
```

**Note**: All implemented transports (TCP, Unix) can be toggled on/off. Future protocols will become toggleable once implemented.

**Implementation**:
```rust
pub struct TransportManager {
    enabled: HashMap<Transport, bool>,
    default: Transport,
}

impl TransportManager {
    pub fn toggle(&mut self, transport: Transport) {
        if transport == Transport::Tcp {
            return; // TCP always enabled
        }
        let current = self.enabled.get(&transport).copied().unwrap_or(false);
        self.enabled.insert(transport, !current);
    }

    pub fn get_available_transports(&self) -> Vec<Transport> {
        self.enabled.iter()
            .filter(|(_, enabled)| **enabled)
            .map(|(t, _)| *t)
            .collect()
    }
}
```

---

### SI-P1-3: Full Menu Bar
**Effort**: 3 (1 week) | **Files**: New `menu.rs`, integrate with winit

**Menus**:
- File: New Tab, New Window, Open Location, Save Page, Print, Quit
- Edit: Undo, Redo, Cut, Copy, Paste, Find
- View: Reload, Stop, Zoom, Full Screen, DevTools
- Transport: (see above)
- Bookmarks: Show Bookmarks, Add Bookmark
- History: Show History, Recent pages
- Help: About, Shortcuts, Report Issue

---

### SI-P1-4: QUIC/HTTP3 Transport
**Effort**: 4 (2-3 weeks) | **Files**: New `quic_connector.rs`

**Dependencies**:
```toml
quinn = "0.11"
```

**Implementation Outline**:
1. Create `QuicConnector` implementing `Service<Uri>`
2. Handle TLS 1.3 certificate validation
3. Implement connection pooling (QUIC connections are expensive to establish but cheap to multiplex)
4. Support 0-RTT resumption
5. Integrate with `TransportUrl` parser

---

### SI-P1-5: Tabs
**Effort**: 4 (2-3 weeks) | **Files**: `window.rs`, new `tab_manager.rs`

**Implementation Approach**:

1. **Tab Data Structure**
```rust
pub struct Tab {
    id: TabId,
    webview: WebView,
    title: String,
    url: ServoUrl,
    favicon: Option<Image>,
    is_loading: bool,
}

pub struct TabManager {
    tabs: Vec<Tab>,
    active_tab: usize,
}
```

2. **Tab Bar UI**
   - Render tab strip above content
   - Handle tab click, close, drag-reorder
   - New tab button (+)

3. **Keyboard Shortcuts**
   - Ctrl+T: New tab
   - Ctrl+W: Close tab
   - Ctrl+Tab: Next tab
   - Ctrl+Shift+Tab: Previous tab
   - Ctrl+1-9: Go to tab N

---

## Transport Protocol Recommendations (ServoIPC Only)

ServoApp does NOT need transport controls - it only uses UDS.

### For ServoIPC

| Transport | Priority | Effort | Use Case | Status |
|-----------|----------|--------|----------|--------|
| **TCP/IP** | P1 | Existing | Standard web | Implemented, toggleable |
| **Unix Sockets** | P1 | Existing | Local IPC | Implemented, toggleable |
| **QUIC/HTTP3** | P3 | 4 | Modern web, performance | Not yet available |
| **Tor** | P2 | 4 | Privacy, .onion sites | Not yet available |
| **I2P** | P3 | 4 | Deep privacy | Not yet available |
| **SSH** | P3 | 3 | Tunneled access | Not yet available |
| **Gemini** | P4 | 3 | Alternative web | Not yet available |
| **WebTransport** | P3 | 4 | Real-time apps | Not yet available |

---

## Technical Specifications

### File Structure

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
│   └── (ServoApp complete - no menu/transport needed)

ports/servoipc/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── config.rs
│   ├── window.rs
│   ├── menu.rs              # NEW: Full menu bar
│   ├── tab_manager.rs       # NEW: Tab management
│   ├── bookmark_manager.rs  # NEW: Bookmarks
│   ├── history_manager.rs   # NEW: Browser history
│   ├── download_manager.rs  # NEW: Downloads
│   ├── url_filter.rs        # NEW: Domain filtering
│   └── transport_manager.rs # NEW: Transport toggles
```

### URL Filter Config Schema

```toml
[browser.url_filter]
enabled = true
mode = "allowlist"
patterns = [
    "*.example.com",
    "app.mycompany.com",
]
on_blocked = "system_browser"
show_warning = true
```

### Transport Toggle Config Schema

```toml
[transports]
default = "tcp"

[transports.quic]
enabled = true
congestion = "cubic"

[transports.tor]
enabled = false
use_bridges = false

[transports.i2p]
enabled = false
```

---

## Implementation Timeline

### ServoApp (Total: ~3 weeks)

| Week | Features | Effort |
|------|----------|--------|
| 1 | SA-P1-1 (JS Bridge), SA-P1-2 (Security Fix) | 4 days |
| 2 | SA-P1-3 (External Links), SA-P1-4 (Tests) | 4 days |
| 3 | SA-P2 features (Home, Navigation, DevTools) | 7 days |

### ServoIPC (Total: ~6 weeks for P1+P2)

| Week | Features | Effort |
|------|----------|--------|
| 1-2 | SI-P1-1 (URL Filter), SI-P1-2 (Transport Menu) | 10 days |
| 3-4 | SI-P1-3 (Menu Bar), SI-P1-4 (Tabs) | 14 days |
| 5-6 | SI-P2 (Bookmarks, History, Downloads, Address Bar) | 12 days |
| Future | SI-P3 (QUIC, Tor, I2P, WebTransport) | TBD |

---

## Success Criteria

### ServoApp MVP Complete When:
- [ ] `window.servoApp.showNotification()` works from JavaScript
- [ ] Clicking external links opens system browser
- [ ] All tests pass in CI
- [ ] Can set and navigate to home page

### ServoIPC MVP Complete When:
- [ ] Can set domain allowlist and block others
- [ ] Transport toggle menu works (TCP/Unix currently implemented)
- [ ] Full menu bar with all menus functional
- [ ] Tabs work (create, close, switch)
- [ ] Bookmarks can be saved and loaded

---

**End of Implementation Plan v2.0**
