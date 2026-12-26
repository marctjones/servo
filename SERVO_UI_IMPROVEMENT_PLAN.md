# Servo UI Improvement Plan

## Executive Summary

This document presents a comprehensive plan to modernize the Servo browser UI, incorporating best practices from Windows 11, macOS, and GNOME while integrating support for the extended URL specification with Unix Domain Socket (UDS) capabilities.

## Current State Analysis

### UI Framework
- **Framework**: egui 0.33.2 (Immediate Mode GUI library for Rust)
- **Rendering**: egui_glow with OpenGL backend
- **Window Management**: winit 0.34+ for cross-platform window handling
- **Location**: `/home/user/servoipc/ports/servoshell/desktop/`

### Current Components
1. **Minibrowser** (`minibrowser.rs`)
   - Basic toolbar with back, forward, reload buttons
   - URL address bar (single-line text edit)
   - Tab system with favicon support
   - Status bar for hover information
   - Basic experimental preferences toggle

2. **Window System** (`headed_window.rs`, `app.rs`)
   - Supports windowed and fullscreen modes
   - Basic theme detection (light/dark from system)
   - Event handling through winit
   - DevTools integration

3. **Accessibility**
   - AccessKit integration for screen readers
   - Basic keyboard navigation
   - Limited focus management

### Current Limitations
- Minimal visual styling (basic egui defaults)
- No advanced URL display features for extended spec
- Limited theme customization
- No visual feedback for UDS connections
- Basic tab UI without modern features
- No animation or transitions
- Limited spacing and visual hierarchy

## Design Principles and Goals

### Core Principles
1. **Native Integration**: Respect platform conventions while maintaining Servo identity
2. **Performance**: Maintain egui's immediate mode efficiency
3. **Accessibility**: Enhance screen reader support and keyboard navigation
4. **Security Awareness**: Visual indicators for connection types and security states
5. **Progressive Enhancement**: Iterative improvements without breaking existing functionality

### Design Goals
1. Modern, clean interface inspired by platform best practices
2. Clear visual hierarchy and improved information density
3. Enhanced URL bar with extended URL spec support
4. Visual distinction between TCP and UDS connections
5. Improved tab management and navigation
6. Better theme support with dark/light modes
7. Smooth animations and transitions where appropriate

## Modern UI/UX Best Practices Analysis

### Windows 11 (Fluent Design)
- **Rounded corners**: 8px radius for panels, 4px for buttons
- **Mica/Acrylic materials**: Translucent backgrounds with blur
- **Depth**: Subtle shadows and elevation layers
- **Spacing**: Consistent 8px grid system
- **Animation**: Smooth 200-300ms transitions
- **Typography**: Segoe UI Variable with adaptive sizing

### macOS (Human Interface Guidelines)
- **Visual consistency**: Native controls and behaviors
- **Translucency**: Vibrancy effects for sidebars and toolbars
- **Spacing**: Generous whitespace, 12px minimum padding
- **Typography**: SF Pro with dynamic type sizing
- **Focus indicators**: Blue accent color with 2px rings
- **Smooth scrolling**: Momentum and rubber-band effects

### GNOME (LibAdwaita)
- **Adaptive design**: Responsive layouts for different window sizes
- **Consistent spacing**: 12px base unit
- **Rounded corners**: 12px for windows, 6px for controls
- **Flat design**: Minimal shadows, clear boundaries
- **Dark mode**: First-class dark theme support
- **Accessibility**: High contrast mode support

## Implementation Phases

### Phase 1: Foundation and Core Improvements (Weeks 1-2)

#### 1.1 Enhanced Theme System
```rust
// New theme module: desktop/theme.rs
pub struct ServoTheme {
    pub name: String,
    pub colors: ColorScheme,
    pub spacing: SpacingConfig,
    pub typography: Typography,
    pub animations: AnimationConfig,
}

pub struct ColorScheme {
    pub primary: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub background: Color32,
    pub surface: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub success: Color32,
    pub transport_tcp: Color32,     // For TCP connections
    pub transport_unix: Color32,    // For UDS connections
    pub transport_quic: Color32,    // For future QUIC
}
```

#### 1.2 Improved Spacing and Layout
- Implement 8px grid system
- Add consistent margins and padding
- Create reusable layout components
- Improve responsive behavior

#### 1.3 Typography Enhancement
- Load system fonts appropriately per platform
- Implement font scaling for accessibility
- Add text hierarchy (heading, body, caption sizes)

### Phase 2: Extended URL Bar Implementation (Weeks 3-4)

#### 2.1 Smart URL Display Component
```rust
// New component: desktop/components/url_bar.rs
pub struct UrlBar {
    pub url: TransportUrl,
    pub display_mode: UrlDisplayMode,
    pub security_state: SecurityState,
    pub edit_mode: bool,
}

pub enum UrlDisplayMode {
    Full,           // Show complete URL with transport
    Smart,          // Hide scheme for standard HTTP
    Compact,        // Show only domain
    TransportAware, // Highlight transport type
}
```

#### 2.2 Transport Indicators
- **Visual badges** for connection types:
  ```
  [TCP] example.com
  [UDS] /var/run/app.sock
  [QUIC] example.com (future)
  ```
- **Color coding**:
  - Green for UDS (local, secure)
  - Blue for TCP
  - Purple for QUIC (future)
- **Icon support** for transport types

#### 2.3 URL Auto-completion
- History-based suggestions
- Transport-aware completions
- Socket path suggestions for UDS mode

### Phase 3: Modern Tab Interface (Weeks 5-6)

#### 3.1 Enhanced Tab Component
```rust
// Enhanced tab features
pub struct TabComponent {
    pub favicon: Option<TextureHandle>,
    pub title: String,
    pub url: TransportUrl,
    pub loading_progress: f32,
    pub audio_state: AudioState,
    pub pinned: bool,
}
```

#### 3.2 Tab Features
- **Visual improvements**:
  - Rounded corners (4px radius)
  - Hover effects with smooth transitions
  - Loading progress indicator
  - Audio playing indicator
  - Pin tab functionality
- **Interactions**:
  - Drag and drop reordering
  - Context menu (close, duplicate, pin)
  - Middle-click to close
  - Scroll to switch tabs

### Phase 4: Status and Security Indicators (Week 7)

#### 4.1 Connection Status Bar
```rust
pub struct StatusBar {
    pub connection_type: Transport,
    pub security_state: SecurityState,
    pub socket_path: Option<String>,
    pub performance_metrics: Metrics,
}
```

#### 4.2 Security Visualizations
- **Lock icons** for secure connections
- **Shield icon** for UDS (filesystem security)
- **Warning badges** for mixed content
- **Certificate viewer** for HTTPS

### Phase 5: Animations and Polish (Week 8)

#### 5.1 Smooth Transitions
- Tab switching animations (200ms fade)
- URL bar focus transitions
- Button hover effects
- Loading spinners with smooth rotation

#### 5.2 Visual Effects
- Subtle shadows for depth
- Blur effects for overlays (platform-dependent)
- Smooth scrolling in content areas
- Ripple effects on clicks (optional)

## Specific UI Components

### 1. Enhanced URL Bar
```
┌─────────────────────────────────────────────────────┐
│ 🔒 [UDS] /var/run/servo.sock/api/v1  ⭐ 🔄         │
└─────────────────────────────────────────────────────┘
   │   │            │            │      │  │
   │   │            │            │      │  └── Reload
   │   │            │            │      └── Bookmark
   │   │            │            └── API path
   │   │            └── Socket path
   │   └── Transport badge
   └── Security indicator
```

### 2. Tab Design
```
╭──────────────╮╭──────────────╮╭──────────────╮
│ 🌐 GitHub    ││ 🔧 DevTools  ││ + New Tab    │
│ ─────────    ││              ││              │
╰──────────────╯╰──────────────╯╰──────────────╯
     Active         Inactive        New tab
```

### 3. Toolbar Layout
```
┌──────────────────────────────────────────────────────┐
│ [<] [>] [⟲] │ URL Bar                    │ [≡] [⚙]  │
└──────────────────────────────────────────────────────┘
  Navigation      Address/Search             Menu Settings
```

## Technical Recommendations

### 1. Dependencies to Add
```toml
# Cargo.toml additions
[dependencies]
# For animations
egui-animate = "0.1"  # Or implement custom
# For better icons
egui-phosphor = "0.7"  # Icon library
# For blurred backgrounds (optional)
egui-blur = "0.2"
```

### 2. Code Structure Improvements
```
ports/servoshell/desktop/
├── components/           # New: Reusable UI components
│   ├── mod.rs
│   ├── url_bar.rs       # Smart URL bar
│   ├── tab_bar.rs       # Enhanced tabs
│   ├── status_bar.rs    # Connection status
│   └── toolbar.rs       # Main toolbar
├── theme/               # New: Theme system
│   ├── mod.rs
│   ├── colors.rs
│   ├── spacing.rs
│   └── presets.rs       # Built-in themes
└── minibrowser.rs       # Updated to use components
```

### 3. Platform-Specific Enhancements
```rust
// Platform-specific styling
#[cfg(target_os = "windows")]
fn apply_platform_style(ctx: &egui::Context) {
    // Windows 11 Fluent Design
    ctx.set_pixels_per_point(1.25);
    // Apply Mica effect if available
}

#[cfg(target_os = "macos")]
fn apply_platform_style(ctx: &egui::Context) {
    // macOS styling
    ctx.set_pixels_per_point(2.0); // Retina
    // Vibrancy effects
}

#[cfg(target_os = "linux")]
fn apply_platform_style(ctx: &egui::Context) {
    // GNOME/KDE detection and styling
    if is_gnome() {
        // Apply Adwaita-inspired theme
    }
}
```

## Accessibility Considerations

### 1. Screen Reader Support
- Enhance AccessKit integration
- Add ARIA labels for all interactive elements
- Provide meaningful descriptions for transport types
- Announce connection state changes

### 2. Keyboard Navigation
- **Tab order**: Logical flow through UI elements
- **Shortcuts**:
  - `Ctrl+L`: Focus URL bar
  - `Ctrl+T`: New tab
  - `Ctrl+W`: Close tab
  - `Alt+←/→`: Navigate history
  - `F5`: Reload
  - `F12`: DevTools

### 3. Visual Accessibility
- **High contrast mode**: Detect and respect system settings
- **Font scaling**: Support 75% to 200% scaling
- **Color blind friendly**: Don't rely solely on color
- **Focus indicators**: Clear, consistent focus rings

### 4. Reduced Motion
- Respect `prefers-reduced-motion` system setting
- Provide option to disable animations
- Ensure UI is functional without animations

## Testing Strategy

### 1. Unit Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_bar_display_modes() {
        // Test different URL display modes
    }

    #[test]
    fn test_transport_badge_rendering() {
        // Verify transport badges appear correctly
    }
}
```

### 2. Integration Tests
- Test URL bar with extended URL formats
- Verify theme switching
- Test tab operations
- Validate keyboard navigation

### 3. Visual Regression Tests
- Screenshot comparisons for different themes
- Platform-specific visual tests
- Responsive layout tests

### 4. Accessibility Testing
- Screen reader compatibility
- Keyboard-only navigation
- High contrast mode verification
- Focus management validation

### 5. Performance Testing
- Measure render frame times
- Profile memory usage with many tabs
- Test smooth scrolling performance
- Validate animation frame rates

## Migration Strategy

### 1. Gradual Rollout
- Feature flag for new UI: `--new-ui`
- A/B testing capability
- Fallback to current UI if issues

### 2. User Preferences
```rust
pub struct UIPreferences {
    pub theme: ThemePreference,
    pub animations_enabled: bool,
    pub compact_mode: bool,
    pub show_transport_badges: bool,
}
```

### 3. Documentation
- User guide for new features
- Developer documentation for component API
- Migration guide for customizations

## Success Metrics

### Quantitative
- Frame rate: Maintain 60 FPS during animations
- Memory usage: < 5% increase
- Load time: No regression in startup time
- Accessibility score: WCAG AA compliance

### Qualitative
- User feedback on visual improvements
- Developer experience with new component system
- Platform integration quality
- Extended URL spec usability

## Timeline Summary

- **Weeks 1-2**: Foundation and core improvements
- **Weeks 3-4**: Extended URL bar implementation
- **Weeks 5-6**: Modern tab interface
- **Week 7**: Status and security indicators
- **Week 8**: Animations and polish
- **Week 9**: Testing and bug fixes
- **Week 10**: Documentation and release

## Conclusion

This plan provides a roadmap for transforming Servo's UI into a modern, accessible, and transport-aware browser interface. The phased approach ensures gradual improvement while maintaining stability. The emphasis on the extended URL specification integration makes Servo unique in its support for alternative transport protocols, while the modern design principles ensure it remains competitive with mainstream browsers.

The use of egui's immediate mode architecture allows for rapid iteration and experimentation, while the component-based structure ensures maintainability and reusability. With proper implementation of this plan, Servo will have a distinctive, modern UI that showcases its advanced networking capabilities while providing an excellent user experience.