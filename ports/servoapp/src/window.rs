/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Window management and Servo integration for ServoApp

use crate::bridge::NativeBridge;
use crate::config::AppConfig;
use euclid::{Box2D, Point2D, Scale, Size2D};
use log::{debug, error, info};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use servo::config::opts::Opts;
use servo::config::prefs::Preferences;
use servo::servo_url::ServoUrl;
use servo::user_content_manager::UserContentManager;
use servo::{
    Code, Cursor, InputEvent, Key, KeyState, KeyboardEvent as ServoKeyboardEvent, LoadStatus,
    Location, Modifiers, MouseButton, MouseButtonAction, MouseButtonEvent, MouseMoveEvent,
    NamedKey, OffscreenRenderingContext, RenderingContext, Servo, ServoBuilder, WebView,
    WebViewBuilder, WebViewDelegate, WheelDelta, WheelEvent, WheelMode, WindowRenderingContext,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use thiserror::Error;
use webrender_api::units::DevicePixel;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::window::{CursorIcon, Window};

#[derive(Error, Debug)]
pub enum WindowError {
    #[error("Failed to create event loop: {0}")]
    EventLoop(String),

    #[error("Failed to create window: {0}")]
    Window(String),

    #[error("Failed to create rendering context: {0}")]
    RenderingContext(String),

    #[error("Failed to parse URL: {0}")]
    Url(String),

    #[error("Servo initialization failed: {0}")]
    ServoInit(String),
}

/// Custom events for the ServoApp event loop
#[derive(Debug, Clone)]
pub enum ServoAppEvent {
    /// Servo needs to wake the event loop
    Waker,
}

/// Event loop waker that allows Servo to wake the winit event loop
pub struct ServoAppWaker {
    proxy: Arc<Mutex<winit::event_loop::EventLoopProxy<ServoAppEvent>>>,
}

impl servo::EventLoopWaker for ServoAppWaker {
    fn wake(&self) {
        if let Ok(proxy) = self.proxy.lock() {
            let _ = proxy.send_event(ServoAppEvent::Waker);
        }
    }

    fn clone_box(&self) -> Box<dyn servo::EventLoopWaker> {
        Box::new(ServoAppWaker {
            proxy: self.proxy.clone(),
        })
    }
}

impl ServoAppWaker {
    pub fn new(event_loop: &EventLoop<ServoAppEvent>) -> Self {
        Self {
            proxy: Arc::new(Mutex::new(event_loop.create_proxy())),
        }
    }
}

/// ServoApp window delegate for handling webview events
struct ServoAppDelegate {
    title: RefCell<String>,
    url: RefCell<String>,
}

impl ServoAppDelegate {
    fn new() -> Self {
        Self {
            title: RefCell::new(String::new()),
            url: RefCell::new(String::new()),
        }
    }
}

impl WebViewDelegate for ServoAppDelegate {
    fn notify_url_changed(&self, _webview: WebView, url: url::Url) {
        debug!("URL changed: {}", url);
        *self.url.borrow_mut() = url.to_string();
    }

    fn notify_page_title_changed(&self, _webview: WebView, title: Option<String>) {
        if let Some(title) = title {
            debug!("Title changed: {}", title);
            *self.title.borrow_mut() = title;
        }
    }

    fn notify_cursor_changed(&self, _webview: WebView, cursor: Cursor) {
        debug!("Cursor changed: {:?}", cursor);
    }

    fn notify_load_status_changed(&self, _webview: WebView, status: LoadStatus) {
        debug!("Load status: {:?}", status);
    }

    fn notify_history_changed(&self, _webview: WebView, _entries: Vec<url::Url>, _current: usize) {
        debug!("History changed");
    }
}

/// The main ServoApp window structure
pub struct ServoAppWindow {
    winit_window: Window,
    window_rendering_context: Rc<WindowRenderingContext>,
    rendering_context: Rc<OffscreenRenderingContext>,
    hidpi_factor: Cell<f64>,
    cursor_pos: Cell<Point2D<f32, DevicePixel>>,
    modifiers: Cell<Modifiers>,
}

impl ServoAppWindow {
    pub fn new(event_loop: &ActiveEventLoop, config: &AppConfig) -> Result<Self, WindowError> {
        // Create window attributes
        let window_attr = Window::default_attributes()
            .with_title(config.window_title().to_string())
            .with_inner_size(LogicalSize::new(
                config.window.width as f64,
                config.window.height as f64,
            ))
            .with_min_inner_size(LogicalSize::new(
                config.window.min_width as f64,
                config.window.min_height as f64,
            ))
            .with_resizable(config.window.resizable)
            .with_decorations(!config.window.frameless)
            .with_visible(false); // Start hidden, show after setup

        // Create window
        let winit_window = event_loop
            .create_window(window_attr)
            .map_err(|e| WindowError::Window(e.to_string()))?;

        // Get raw handles
        let window_handle = winit_window
            .window_handle()
            .map_err(|e| WindowError::Window(e.to_string()))?;
        let display_handle = event_loop
            .display_handle()
            .map_err(|e| WindowError::Window(e.to_string()))?;

        // Create window rendering context (renders to screen)
        let window_rendering_context = Rc::new(
            WindowRenderingContext::new(display_handle, window_handle, winit_window.inner_size())
                .map_err(|_| {
                WindowError::RenderingContext(
                    "Failed to create window rendering context".to_string(),
                )
            })?,
        );

        // Make context current (required before GL operations)
        window_rendering_context.make_current().map_err(|_| {
            WindowError::RenderingContext("Failed to make context current".to_string())
        })?;

        // Create offscreen rendering context (Servo renders here)
        let rendering_context =
            Rc::new(window_rendering_context.offscreen_context(winit_window.inner_size()));

        let hidpi_factor = winit_window.scale_factor();

        Ok(Self {
            winit_window,
            window_rendering_context,
            rendering_context,
            hidpi_factor: Cell::new(hidpi_factor),
            cursor_pos: Cell::new(Point2D::zero()),
            modifiers: Cell::new(Modifiers::empty()),
        })
    }

    pub fn rendering_context(&self) -> Rc<dyn RenderingContext> {
        self.rendering_context.clone()
    }

    pub fn show(&self) {
        self.winit_window.set_visible(true);
    }

    pub fn hidpi_factor(&self) -> f64 {
        self.hidpi_factor.get()
    }

    pub fn size(&self) -> Size2D<i32, DevicePixel> {
        let size = self.winit_window.inner_size();
        Size2D::new(size.width as i32, size.height as i32)
    }

    pub fn request_redraw(&self) {
        self.winit_window.request_redraw();
    }

    pub fn resize(&self, size: PhysicalSize<u32>) {
        self.window_rendering_context.resize(size);
        self.rendering_context.resize(size);
    }

    pub fn present(&self) {
        self.window_rendering_context.present();
    }

    pub fn set_cursor(&self, cursor: Cursor) {
        let cursor_icon = match cursor {
            Cursor::Default => CursorIcon::Default,
            Cursor::Pointer => CursorIcon::Pointer,
            Cursor::ContextMenu => CursorIcon::ContextMenu,
            Cursor::Help => CursorIcon::Help,
            Cursor::Progress => CursorIcon::Progress,
            Cursor::Wait => CursorIcon::Wait,
            Cursor::Cell => CursorIcon::Cell,
            Cursor::Crosshair => CursorIcon::Crosshair,
            Cursor::Text => CursorIcon::Text,
            Cursor::VerticalText => CursorIcon::VerticalText,
            Cursor::Alias => CursorIcon::Alias,
            Cursor::Copy => CursorIcon::Copy,
            Cursor::Move => CursorIcon::Move,
            Cursor::NoDrop => CursorIcon::NoDrop,
            Cursor::NotAllowed => CursorIcon::NotAllowed,
            Cursor::Grab => CursorIcon::Grab,
            Cursor::Grabbing => CursorIcon::Grabbing,
            Cursor::EResize => CursorIcon::EResize,
            Cursor::NResize => CursorIcon::NResize,
            Cursor::NeResize => CursorIcon::NeResize,
            Cursor::NwResize => CursorIcon::NwResize,
            Cursor::SResize => CursorIcon::SResize,
            Cursor::SeResize => CursorIcon::SeResize,
            Cursor::SwResize => CursorIcon::SwResize,
            Cursor::WResize => CursorIcon::WResize,
            Cursor::EwResize => CursorIcon::EwResize,
            Cursor::NsResize => CursorIcon::NsResize,
            Cursor::NeswResize => CursorIcon::NeswResize,
            Cursor::NwseResize => CursorIcon::NwseResize,
            Cursor::ColResize => CursorIcon::ColResize,
            Cursor::RowResize => CursorIcon::RowResize,
            Cursor::AllScroll => CursorIcon::AllScroll,
            Cursor::ZoomIn => CursorIcon::ZoomIn,
            Cursor::ZoomOut => CursorIcon::ZoomOut,
            _ => CursorIcon::Default,
        };
        self.winit_window.set_cursor(cursor_icon);
    }

    /// Update cursor position
    pub fn set_cursor_pos(&self, position: PhysicalPosition<f64>) {
        self.cursor_pos
            .set(Point2D::new(position.x as f32, position.y as f32));
    }

    /// Get current cursor position
    pub fn cursor_pos(&self) -> Point2D<f32, DevicePixel> {
        self.cursor_pos.get()
    }

    /// Update modifiers state
    pub fn set_modifiers(&self, modifiers: ModifiersState) {
        let mut mods = Modifiers::empty();
        if modifiers.shift_key() {
            mods |= Modifiers::SHIFT;
        }
        if modifiers.control_key() {
            mods |= Modifiers::CONTROL;
        }
        if modifiers.alt_key() {
            mods |= Modifiers::ALT;
        }
        if modifiers.super_key() {
            mods |= Modifiers::META;
        }
        self.modifiers.set(mods);
    }

    /// Get current modifiers
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers.get()
    }
}

/// The main ServoApp application handler
pub struct ServoApp {
    config: AppConfig,
    opts: Opts,
    preferences: Preferences,
    window: Option<Rc<ServoAppWindow>>,
    servo: Option<Servo>,
    webview: Option<WebView>,
    delegate: Rc<ServoAppDelegate>,
    waker: Option<Box<dyn servo::EventLoopWaker>>,
    animating: Cell<bool>,
    native_bridge: RefCell<NativeBridge>,
}

impl ServoApp {
    pub fn new(config: AppConfig, event_loop: &EventLoop<ServoAppEvent>) -> Self {
        // Create default opts and preferences
        let opts = Opts::default();
        let preferences = Preferences::default();
        let waker = ServoAppWaker::new(event_loop);

        Self {
            config,
            opts,
            preferences,
            window: None,
            servo: None,
            webview: None,
            delegate: Rc::new(ServoAppDelegate::new()),
            waker: Some(Box::new(waker)),
            animating: Cell::new(false),
            native_bridge: RefCell::new(NativeBridge::new()),
        }
    }

    fn is_animating(&self) -> bool {
        self.animating.get()
    }

    fn paint(&self) {
        if let Some(ref window) = self.window {
            window.present();
        }
    }
}

impl ApplicationHandler<ServoAppEvent> for ServoApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        info!("Creating window for {}", self.config.app.name);

        // Create window
        let window = match ServoAppWindow::new(event_loop, &self.config) {
            Ok(w) => Rc::new(w),
            Err(e) => {
                error!("Failed to create window: {}", e);
                event_loop.exit();
                return;
            },
        };

        // Take the waker
        let waker = match self.waker.take() {
            Some(w) => w,
            None => {
                error!("Waker already consumed");
                event_loop.exit();
                return;
            },
        };

        // Initialize Servo
        let user_content_manager = UserContentManager::new();
        let protocol_registry = servo::net::protocols::ProtocolRegistry::default();

        let servo = ServoBuilder::new(window.rendering_context())
            .opts(self.opts.clone())
            .preferences(self.preferences.clone())
            .user_content_manager(user_content_manager)
            .protocol_registry(protocol_registry)
            .event_loop_waker(waker)
            .build();

        // Note: Don't call servo.setup_logging() here - logging is already initialized in main

        // Create webview with the backend URL
        // Use TransportUrl to parse transport-aware URLs like http::unix///path
        let url_string = self.config.backend_url();
        let (url, transport, socket_path) =
            match net::transport_url::TransportUrl::parse(&url_string) {
                Ok(transport_url) => {
                    let transport = transport_url.transport().clone();
                    let socket_path = transport_url.unix_socket_path().map(|s| s.to_string());
                    let url = transport_url.into_url();
                    (url, Some(transport), socket_path)
                },
                Err(e) => {
                    error!("Failed to parse URL '{}': {}", url_string, e);
                    event_loop.exit();
                    return;
                },
            };

        info!(
            "Loading URL: {} with transport {:?}, socket_path {:?}",
            url, transport, socket_path
        );

        // Create webview with the actual URL and transport info
        let webview = WebViewBuilder::new(&servo)
            .url(url.into_url())
            .transport(
                transport.unwrap_or(net::transport_url::Transport::Tcp),
                socket_path,
            )
            .hidpi_scale_factor(Scale::new(window.hidpi_factor() as f32))
            .delegate(self.delegate.clone())
            .build();

        // Resize webview to window size
        let size = window.size();
        let rect = Box2D::from_origin_and_size(
            Point2D::origin(),
            Size2D::new(size.width as f32, size.height as f32),
        );
        webview.move_resize(rect);

        // Store everything
        self.servo = Some(servo);
        self.webview = Some(webview.clone());
        self.window = Some(window.clone());

        // Show window
        window.show();
        window.request_redraw();

        info!("Window created and Servo initialized");
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::RedrawRequested => {
                // Pump Servo event loop
                if let Some(ref servo) = self.servo {
                    self.animating.set(!servo.spin_event_loop());
                }
                self.paint();
            },

            WindowEvent::Resized(size) => {
                if let Some(ref window) = self.window {
                    window.resize(size);
                    if let Some(ref webview) = self.webview {
                        let rect = Box2D::from_origin_and_size(
                            Point2D::origin(),
                            Size2D::new(size.width as f32, size.height as f32),
                        );
                        webview.move_resize(rect);
                    }
                }
            },

            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(ref window) = self.window {
                    window.hidpi_factor.set(scale_factor);
                }
            },

            WindowEvent::CloseRequested => {
                info!("Close requested");
                event_loop.exit();
            },

            WindowEvent::Focused(_focused) => {
                // Focus is handled at the app level, not webview level
            },

            WindowEvent::ModifiersChanged(modifiers) => {
                if let Some(ref window) = self.window {
                    window.set_modifiers(modifiers.state());
                }
            },

            WindowEvent::CursorMoved { position, .. } => {
                if let Some(ref window) = self.window {
                    window.set_cursor_pos(position);
                    let point = window.cursor_pos();
                    if let Some(ref webview) = self.webview {
                        webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(
                            point.into(),
                        )));
                    }
                }
            },

            WindowEvent::MouseInput { state, button, .. } => {
                if let Some(ref window) = self.window {
                    let servo_button = match button {
                        winit::event::MouseButton::Left => MouseButton::Left,
                        winit::event::MouseButton::Right => MouseButton::Right,
                        winit::event::MouseButton::Middle => MouseButton::Middle,
                        winit::event::MouseButton::Back => MouseButton::Back,
                        winit::event::MouseButton::Forward => MouseButton::Forward,
                        winit::event::MouseButton::Other(n) => MouseButton::Other(n),
                    };
                    let action = match state {
                        ElementState::Pressed => MouseButtonAction::Down,
                        ElementState::Released => MouseButtonAction::Up,
                    };
                    let point = window.cursor_pos();
                    if let Some(ref webview) = self.webview {
                        webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                            action,
                            servo_button,
                            point.into(),
                        )));
                    }
                }
            },

            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(ref window) = self.window {
                    let (dx, dy) = match delta {
                        MouseScrollDelta::LineDelta(x, y) => (x as f64 * 38.0, y as f64 * 38.0),
                        MouseScrollDelta::PixelDelta(d) => (d.x, d.y),
                    };
                    let point = window.cursor_pos();
                    if let Some(ref webview) = self.webview {
                        let wheel_delta = WheelDelta {
                            x: dx,
                            y: dy,
                            z: 0.0,
                            mode: WheelMode::DeltaPixel,
                        };
                        webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                            wheel_delta,
                            point.into(),
                        )));
                    }
                }
            },

            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(ref webview) = self.webview {
                    // Convert winit key event to Servo keyboard event
                    let state = match event.state {
                        ElementState::Pressed => KeyState::Down,
                        ElementState::Released => KeyState::Up,
                    };

                    let modifiers = self
                        .window
                        .as_ref()
                        .map(|w| w.modifiers())
                        .unwrap_or(Modifiers::empty());

                    // Create keyboard event using servo's Key type
                    let key = match event.logical_key {
                        winit::keyboard::Key::Character(ref c) => Key::Character(c.to_string()),
                        winit::keyboard::Key::Named(named) => match named {
                            winit::keyboard::NamedKey::Enter => Key::Named(NamedKey::Enter),
                            winit::keyboard::NamedKey::Tab => Key::Named(NamedKey::Tab),
                            winit::keyboard::NamedKey::Space => Key::Character(" ".to_string()),
                            winit::keyboard::NamedKey::Backspace => Key::Named(NamedKey::Backspace),
                            winit::keyboard::NamedKey::Escape => Key::Named(NamedKey::Escape),
                            winit::keyboard::NamedKey::ArrowLeft => Key::Named(NamedKey::ArrowLeft),
                            winit::keyboard::NamedKey::ArrowRight => {
                                Key::Named(NamedKey::ArrowRight)
                            },
                            winit::keyboard::NamedKey::ArrowUp => Key::Named(NamedKey::ArrowUp),
                            winit::keyboard::NamedKey::ArrowDown => Key::Named(NamedKey::ArrowDown),
                            winit::keyboard::NamedKey::Home => Key::Named(NamedKey::Home),
                            winit::keyboard::NamedKey::End => Key::Named(NamedKey::End),
                            winit::keyboard::NamedKey::PageUp => Key::Named(NamedKey::PageUp),
                            winit::keyboard::NamedKey::PageDown => Key::Named(NamedKey::PageDown),
                            winit::keyboard::NamedKey::Delete => Key::Named(NamedKey::Delete),
                            winit::keyboard::NamedKey::Insert => Key::Named(NamedKey::Insert),
                            _ => Key::Named(NamedKey::Unidentified),
                        },
                        _ => Key::Named(NamedKey::Unidentified),
                    };

                    let keyboard_event = ServoKeyboardEvent::new_without_event(
                        state,
                        key,
                        Code::Unidentified,
                        Location::Standard,
                        modifiers,
                        event.repeat,
                        false,
                    );

                    webview.notify_input_event(InputEvent::Keyboard(keyboard_event));
                }
            },

            _ => {},
        }

        // Update control flow
        if self.is_animating() {
            event_loop.set_control_flow(ControlFlow::Poll);
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: ServoAppEvent) {
        match event {
            ServoAppEvent::Waker => {
                // Servo sent a waker event
                if let Some(ref servo) = self.servo {
                    self.animating.set(!servo.spin_event_loop());
                }

                if let Some(ref window) = self.window {
                    window.request_redraw();
                }
            },
        }

        // Update control flow
        if self.is_animating() {
            event_loop.set_control_flow(ControlFlow::Poll);
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        info!("Application suspended");
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        info!("Application exiting");
        // Clean up Servo
        if let Some(servo) = self.servo.take() {
            servo.deinit();
        }
    }
}

/// Run the ServoApp with the given configuration
pub fn run(config: AppConfig) -> Result<(), WindowError> {
    // Create event loop
    let event_loop = EventLoop::<ServoAppEvent>::with_user_event()
        .build()
        .map_err(|e| WindowError::EventLoop(e.to_string()))?;

    // Create app
    let mut app = ServoApp::new(config, &event_loop);

    // Run event loop
    event_loop
        .run_app(&mut app)
        .map_err(|e| WindowError::EventLoop(e.to_string()))?;

    Ok(())
}
