# ServoApp Implementation Plan

A detailed, incremental implementation plan to build ServoApp - a language-agnostic desktop application framework using Servo + Unix Domain Sockets.

## Overview

Build in small increments, getting working demos as quickly as possible:

1. **Sprint 1**: Foundation + Simple Flask Demo (3-4 days)
2. **Sprint 2**: PHP Support + PHP Demo (1-2 days)
3. **Sprint 3**: Real-world App (Kanboard) (2-3 days)
4. **Sprint 4**: Native Integration APIs (3-4 days)

---

## Sprint 1: Foundation + Flask Demo

### Goal
Get a simple Flask app running as a "desktop app" with ServoApp.

### Tasks

#### 1.1 Directory Structure (Day 1, Morning)
```
ports/servoapp/
├── Cargo.toml
├── src/
│   ├── main.rs           # Entry point
│   ├── lib.rs
│   ├── config.rs         # Config parsing
│   ├── process.rs        # Backend process management
│   └── app.rs            # App window (reuse from servoshell)
└── examples/
    └── hello-flask/
        ├── app.toml
        └── backend/
            └── app.py
```

#### 1.2 Config Parser (Day 1, Afternoon)
Simple TOML parser for `app.toml`:

```rust
// config.rs
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AppConfig {
    pub app: AppInfo,
    pub backend: BackendConfig,
    pub window: WindowConfig,
}

#[derive(Deserialize)]
pub struct AppInfo {
    pub name: String,
    #[serde(default)]
    pub version: String,
}

#[derive(Deserialize)]
pub struct BackendConfig {
    pub command: String,
    pub socket_path: String,
    #[serde(default)]
    pub working_directory: Option<String>,
    #[serde(default = "default_health_endpoint")]
    pub health_check_endpoint: String,
}

#[derive(Deserialize)]
pub struct WindowConfig {
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default)]
    pub title: Option<String>,
}

impl AppConfig {
    pub fn from_file(path: &str) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path)?;
        toml::from_str(&content).map_err(ConfigError::Parse)
    }
}
```

#### 1.3 Process Manager (Day 2)
Spawn and manage backend process:

```rust
// process.rs
use std::process::{Child, Command, Stdio};
use std::path::Path;
use std::time::Duration;

pub struct BackendProcess {
    child: Child,
    socket_path: String,
}

impl BackendProcess {
    pub fn spawn(config: &BackendConfig) -> Result<Self, ProcessError> {
        // Parse command into program and args
        let parts: Vec<&str> = config.command.split_whitespace().collect();
        let program = parts[0];
        let args = &parts[1..];

        // Set working directory
        let work_dir = config.working_directory
            .as_ref()
            .map(|d| Path::new(d))
            .unwrap_or(Path::new("."));

        // Spawn process
        let child = Command::new(program)
            .args(args)
            .current_dir(work_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        Ok(BackendProcess {
            child,
            socket_path: config.socket_path.clone(),
        })
    }

    pub fn wait_for_socket(&self, timeout: Duration) -> Result<(), ProcessError> {
        let start = std::time::Instant::now();
        while start.elapsed() < timeout {
            if Path::new(&self.socket_path).exists() {
                // Extra wait for server to be ready
                std::thread::sleep(Duration::from_millis(500));
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Err(ProcessError::SocketTimeout)
    }

    pub fn kill(&mut self) -> Result<(), ProcessError> {
        self.child.kill()?;
        // Clean up socket file
        let _ = std::fs::remove_file(&self.socket_path);
        Ok(())
    }
}

impl Drop for BackendProcess {
    fn drop(&mut self) {
        let _ = self.kill();
    }
}
```

#### 1.4 App Window (Day 2-3)
Modify servoshell to create minimal window without browser chrome:

```rust
// app.rs
// Key modifications from servoshell:
// 1. No URL bar
// 2. No navigation buttons
// 3. No tabs
// 4. Load URL directly from config

pub struct ServoApp {
    config: AppConfig,
    backend: BackendProcess,
    // Reuse Servo components from servoshell
}

impl ServoApp {
    pub fn new(config: AppConfig, backend: BackendProcess) -> Self {
        ServoApp { config, backend }
    }

    pub fn run(self) {
        // Construct UDS URL from socket path
        let url = format!("http::unix//{}/", self.config.backend.socket_path);

        // Launch Servo window
        // Reuse most of servoshell but:
        // - Skip minibrowser toolbar
        // - Load URL directly
        // - Set window title from config
    }
}
```

#### 1.5 Main Entry Point (Day 3)
```rust
// main.rs
use servoapp::{AppConfig, BackendProcess, ServoApp};
use std::env;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get config path from args or use default
    let config_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "app.toml".to_string());

    println!("Loading config from: {}", config_path);

    // Parse config
    let config = AppConfig::from_file(&config_path)?;
    println!("Starting app: {}", config.app.name);

    // Start backend
    println!("Starting backend: {}", config.backend.command);
    let backend = BackendProcess::spawn(&config.backend)?;

    // Wait for socket
    println!("Waiting for socket: {}", config.backend.socket_path);
    backend.wait_for_socket(Duration::from_secs(10))?;
    println!("Backend ready!");

    // Run app
    let app = ServoApp::new(config, backend);
    app.run();

    Ok(())
}
```

#### 1.6 Flask Demo (Day 3)
```python
# examples/hello-flask/backend/app.py
from flask import Flask, render_template_string

app = Flask(__name__)

HTML = '''
<!DOCTYPE html>
<html>
<head>
    <title>Hello ServoApp</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            display: flex;
            justify-content: center;
            align-items: center;
            height: 100vh;
            margin: 0;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
        }
        .container {
            background: white;
            padding: 40px;
            border-radius: 10px;
            box-shadow: 0 10px 40px rgba(0,0,0,0.3);
            text-align: center;
        }
        h1 { color: #333; margin-bottom: 10px; }
        p { color: #666; }
        .tech {
            background: #f0f0f0;
            padding: 10px;
            border-radius: 5px;
            margin-top: 20px;
            font-family: monospace;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>Hello ServoApp!</h1>
        <p>This is a Python Flask application running as a desktop app.</p>
        <div class="tech">
            Backend: Python + Flask + Gunicorn<br>
            Frontend: Servo Browser Engine<br>
            Transport: Unix Domain Socket
        </div>
    </div>
</body>
</html>
'''

@app.route('/')
def index():
    return render_template_string(HTML)

@app.route('/health')
def health():
    return {'status': 'ok'}

if __name__ == '__main__':
    app.run()
```

```toml
# examples/hello-flask/app.toml
[app]
name = "Hello ServoApp"
version = "1.0.0"

[backend]
command = "gunicorn app:app --bind unix:/tmp/hello-servoapp.sock --workers 1"
socket_path = "/tmp/hello-servoapp.sock"
working_directory = "backend"
health_check_endpoint = "/health"

[window]
title = "Hello ServoApp"
width = 800
height = 600
```

### Sprint 1 Success Criteria
- [ ] `cargo build -p servoapp` compiles
- [ ] Config file parses correctly
- [ ] Backend process starts and creates socket
- [ ] Window opens without URL bar
- [ ] Flask app content displays in window
- [ ] Clean shutdown when window closes

---

## Sprint 2: PHP Support

### Goal
Demonstrate language flexibility with PHP + php-fpm.

### Tasks

#### 2.1 PHP Demo App
```php
<!-- examples/hello-php/backend/index.php -->
<!DOCTYPE html>
<html>
<head>
    <title>Hello from PHP</title>
    <style>
        body {
            font-family: sans-serif;
            display: flex;
            justify-content: center;
            align-items: center;
            height: 100vh;
            margin: 0;
            background: #3498db;
        }
        .container {
            background: white;
            padding: 40px;
            border-radius: 10px;
            text-align: center;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>Hello from PHP!</h1>
        <p>PHP Version: <?php echo phpversion(); ?></p>
        <p>Server Time: <?php echo date('Y-m-d H:i:s'); ?></p>
        <p>This proves ServoApp works with ANY language.</p>
    </div>
</body>
</html>
```

#### 2.2 PHP Config
```toml
# examples/hello-php/app.toml
[app]
name = "Hello PHP"

[backend]
# Using php built-in server with Unix socket (PHP 7.4+)
command = "php -S unix:/tmp/hello-php.sock -t ."
socket_path = "/tmp/hello-php.sock"
working_directory = "backend"

[window]
title = "Hello PHP"
width = 600
height = 400
```

### Sprint 2 Success Criteria
- [ ] PHP app runs via ServoApp
- [ ] Demonstrates language flexibility
- [ ] Same config format works for both Python and PHP

---

## Sprint 3: Real-World App (Kanboard)

### Goal
Run a real, popular open-source application to prove the concept works for production apps.

**Why Kanboard?**
- Popular Kanban board application
- PHP + SQLite (no external database needed)
- Simple to configure
- Used in production by many organizations
- Clear demonstration of value

### Tasks

#### 3.1 Kanboard Setup
```bash
# Download Kanboard
curl -L https://github.com/kanboard/kanboard/archive/refs/tags/v1.2.34.tar.gz | tar xz

# Configure for SQLite (default)
cp kanboard-1.2.34/config.default.php kanboard-1.2.34/config.php
```

#### 3.2 Kanboard Config
```toml
# examples/kanboard/app.toml
[app]
name = "Kanboard"
version = "1.2.34"

[backend]
command = "php -S unix:/tmp/kanboard.sock -t ."
socket_path = "/tmp/kanboard.sock"
working_directory = "kanboard-1.2.34"

[window]
title = "Kanboard - Project Management"
width = 1200
height = 800
```

#### 3.3 Custom Kanboard Config
```php
// examples/kanboard/kanboard-1.2.34/config.php
<?php
// Use SQLite
define('DB_DRIVER', 'sqlite');
define('DB_FILENAME', DATA_DIR.DIRECTORY_SEPARATOR.'db.sqlite');

// Disable features that don't make sense for desktop app
define('ENABLE_URL_REWRITE', false);
```

### Sprint 3 Success Criteria
- [ ] Kanboard installs and configures
- [ ] Runs as desktop app via ServoApp
- [ ] Can create projects, tasks, etc.
- [ ] Data persists in SQLite
- [ ] Feels like a native desktop app

---

## Sprint 4: Native Integration APIs

### Goal
Add JavaScript APIs to access native functionality, then build a demo app that uses them.

### Tasks

#### 4.1 Native Bridge Infrastructure
```rust
// bridge.rs
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct FileDialogResult {
    pub cancelled: bool,
    pub paths: Vec<String>,
}

pub struct NativeBridge {
    // Handle to communicate with Servo's JavaScript engine
}

impl NativeBridge {
    pub fn handle_request(&self, method: &str, params: serde_json::Value) -> serde_json::Value {
        match method {
            "showOpenDialog" => self.show_open_dialog(params),
            "showSaveDialog" => self.show_save_dialog(params),
            "showNotification" => self.show_notification(params),
            "getAppVersion" => self.get_app_version(),
            "quit" => self.quit(),
            _ => serde_json::json!({"error": "Unknown method"})
        }
    }

    fn show_open_dialog(&self, params: serde_json::Value) -> serde_json::Value {
        // Use rfd (Rust File Dialog) crate
        use rfd::FileDialog;

        let dialog = FileDialog::new();

        if let Some(paths) = dialog.pick_files() {
            serde_json::json!({
                "cancelled": false,
                "paths": paths.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>()
            })
        } else {
            serde_json::json!({
                "cancelled": true,
                "paths": []
            })
        }
    }

    fn show_notification(&self, params: serde_json::Value) -> serde_json::Value {
        // Use notify-rust crate
        use notify_rust::Notification;

        let title = params["title"].as_str().unwrap_or("Notification");
        let body = params["body"].as_str().unwrap_or("");

        Notification::new()
            .summary(title)
            .body(body)
            .show()
            .ok();

        serde_json::json!({"success": true})
    }
}
```

#### 4.2 JavaScript API Injection
Inject `window.servoApp` object into pages:

```javascript
// Injected into every page
window.servoApp = {
    // App info
    version: '1.0.0',
    platform: 'linux', // or 'darwin', 'win32'

    // File dialogs
    async showOpenDialog(options = {}) {
        return await window.__servoAppBridge__('showOpenDialog', options);
    },

    async showSaveDialog(options = {}) {
        return await window.__servoAppBridge__('showSaveDialog', options);
    },

    // Notifications
    async showNotification(title, body) {
        return await window.__servoAppBridge__('showNotification', { title, body });
    },

    // Clipboard
    async writeClipboard(text) {
        return await window.__servoAppBridge__('writeClipboard', { text });
    },

    async readClipboard() {
        return await window.__servoAppBridge__('readClipboard', {});
    },

    // App lifecycle
    quit() {
        window.__servoAppBridge__('quit', {});
    }
};
```

#### 4.3 Demo App: Note Taker
Full-featured demo using native APIs:

```python
# examples/notes-app/backend/app.py
from flask import Flask, render_template_string, request, jsonify
import json
import os

app = Flask(__name__)
NOTES_FILE = 'notes.json'

def load_notes():
    if os.path.exists(NOTES_FILE):
        with open(NOTES_FILE) as f:
            return json.load(f)
    return []

def save_notes(notes):
    with open(NOTES_FILE, 'w') as f:
        json.dump(notes, f, indent=2)

HTML = '''
<!DOCTYPE html>
<html>
<head>
    <title>Notes</title>
    <style>
        * { box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, sans-serif;
            margin: 0;
            padding: 20px;
            background: #f5f5f5;
        }
        .toolbar {
            display: flex;
            gap: 10px;
            margin-bottom: 20px;
        }
        button {
            padding: 10px 20px;
            border: none;
            border-radius: 5px;
            cursor: pointer;
            font-size: 14px;
        }
        .primary { background: #007bff; color: white; }
        .secondary { background: #6c757d; color: white; }
        .notes-list {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
            gap: 15px;
        }
        .note {
            background: white;
            padding: 15px;
            border-radius: 8px;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
        }
        .note h3 { margin: 0 0 10px 0; }
        .note p { margin: 0; color: #666; }
        .note-actions {
            margin-top: 10px;
            display: flex;
            gap: 5px;
        }
        .note-actions button {
            padding: 5px 10px;
            font-size: 12px;
        }
        #editor {
            display: none;
            position: fixed;
            top: 0; left: 0; right: 0; bottom: 0;
            background: rgba(0,0,0,0.5);
            padding: 50px;
        }
        #editor .content {
            background: white;
            padding: 20px;
            border-radius: 10px;
            max-width: 600px;
            margin: 0 auto;
        }
        #editor input, #editor textarea {
            width: 100%;
            padding: 10px;
            margin-bottom: 10px;
            border: 1px solid #ddd;
            border-radius: 5px;
        }
        #editor textarea { height: 200px; resize: vertical; }
    </style>
</head>
<body>
    <h1>My Notes</h1>

    <div class="toolbar">
        <button class="primary" onclick="newNote()">New Note</button>
        <button class="secondary" onclick="importFile()">Import from File</button>
        <button class="secondary" onclick="exportNotes()">Export All</button>
    </div>

    <div class="notes-list" id="notesList"></div>

    <div id="editor">
        <div class="content">
            <h2 id="editorTitle">New Note</h2>
            <input type="text" id="noteTitle" placeholder="Title">
            <textarea id="noteContent" placeholder="Content"></textarea>
            <div style="display: flex; gap: 10px;">
                <button class="primary" onclick="saveNote()">Save</button>
                <button class="secondary" onclick="closeEditor()">Cancel</button>
            </div>
        </div>
    </div>

    <script>
        let notes = [];
        let editingId = null;

        async function loadNotes() {
            const res = await fetch('/api/notes');
            notes = await res.json();
            renderNotes();
        }

        function renderNotes() {
            const list = document.getElementById('notesList');
            list.innerHTML = notes.map(note => `
                <div class="note">
                    <h3>${note.title}</h3>
                    <p>${note.content.substring(0, 100)}${note.content.length > 100 ? '...' : ''}</p>
                    <div class="note-actions">
                        <button onclick="editNote('${note.id}')">Edit</button>
                        <button onclick="deleteNote('${note.id}')">Delete</button>
                    </div>
                </div>
            `).join('');
        }

        function newNote() {
            editingId = null;
            document.getElementById('editorTitle').textContent = 'New Note';
            document.getElementById('noteTitle').value = '';
            document.getElementById('noteContent').value = '';
            document.getElementById('editor').style.display = 'block';
        }

        function editNote(id) {
            const note = notes.find(n => n.id === id);
            if (note) {
                editingId = id;
                document.getElementById('editorTitle').textContent = 'Edit Note';
                document.getElementById('noteTitle').value = note.title;
                document.getElementById('noteContent').value = note.content;
                document.getElementById('editor').style.display = 'block';
            }
        }

        async function saveNote() {
            const title = document.getElementById('noteTitle').value;
            const content = document.getElementById('noteContent').value;

            if (editingId) {
                await fetch(`/api/notes/${editingId}`, {
                    method: 'PUT',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({title, content})
                });
            } else {
                await fetch('/api/notes', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({title, content})
                });
            }

            closeEditor();
            loadNotes();

            // Show native notification
            if (window.servoApp) {
                window.servoApp.showNotification('Note Saved', title);
            }
        }

        async function deleteNote(id) {
            if (confirm('Delete this note?')) {
                await fetch(`/api/notes/${id}`, {method: 'DELETE'});
                loadNotes();
            }
        }

        function closeEditor() {
            document.getElementById('editor').style.display = 'none';
        }

        async function importFile() {
            if (window.servoApp) {
                const result = await window.servoApp.showOpenDialog({
                    filters: [{name: 'Text', extensions: ['txt', 'md']}]
                });

                if (!result.cancelled && result.paths.length > 0) {
                    // Read file via backend
                    const res = await fetch('/api/import', {
                        method: 'POST',
                        headers: {'Content-Type': 'application/json'},
                        body: JSON.stringify({path: result.paths[0]})
                    });
                    loadNotes();
                }
            } else {
                alert('Native file dialog not available');
            }
        }

        async function exportNotes() {
            if (window.servoApp) {
                const result = await window.servoApp.showSaveDialog({
                    defaultName: 'notes.json',
                    filters: [{name: 'JSON', extensions: ['json']}]
                });

                if (!result.cancelled) {
                    await fetch('/api/export', {
                        method: 'POST',
                        headers: {'Content-Type': 'application/json'},
                        body: JSON.stringify({path: result.path})
                    });
                    window.servoApp.showNotification('Export Complete', `Saved to ${result.path}`);
                }
            }
        }

        // Load notes on startup
        loadNotes();
    </script>
</body>
</html>
'''

@app.route('/')
def index():
    return render_template_string(HTML)

@app.route('/api/notes', methods=['GET'])
def get_notes():
    return jsonify(load_notes())

@app.route('/api/notes', methods=['POST'])
def create_note():
    notes = load_notes()
    data = request.json
    note = {
        'id': str(len(notes) + 1),
        'title': data['title'],
        'content': data['content']
    }
    notes.append(note)
    save_notes(notes)
    return jsonify(note)

@app.route('/api/notes/<id>', methods=['PUT'])
def update_note(id):
    notes = load_notes()
    data = request.json
    for note in notes:
        if note['id'] == id:
            note['title'] = data['title']
            note['content'] = data['content']
            break
    save_notes(notes)
    return jsonify({'success': True})

@app.route('/api/notes/<id>', methods=['DELETE'])
def delete_note(id):
    notes = load_notes()
    notes = [n for n in notes if n['id'] != id]
    save_notes(notes)
    return jsonify({'success': True})

@app.route('/api/import', methods=['POST'])
def import_file():
    path = request.json['path']
    with open(path) as f:
        content = f.read()
    notes = load_notes()
    note = {
        'id': str(len(notes) + 1),
        'title': os.path.basename(path),
        'content': content
    }
    notes.append(note)
    save_notes(notes)
    return jsonify(note)

@app.route('/api/export', methods=['POST'])
def export_notes():
    path = request.json['path']
    notes = load_notes()
    with open(path, 'w') as f:
        json.dump(notes, f, indent=2)
    return jsonify({'success': True})

if __name__ == '__main__':
    app.run()
```

```toml
# examples/notes-app/app.toml
[app]
name = "Notes"
version = "1.0.0"

[backend]
command = "gunicorn app:app --bind unix:/tmp/notes-app.sock --workers 1"
socket_path = "/tmp/notes-app.sock"
working_directory = "backend"

[window]
title = "Notes"
width = 1000
height = 700
```

### Sprint 4 Success Criteria
- [ ] Native file dialogs work from JavaScript
- [ ] Notifications appear in system
- [ ] Notes app can import/export files
- [ ] Clipboard operations work
- [ ] App can be quit programmatically

---

## Timeline Summary

| Sprint | Duration | Deliverable |
|--------|----------|-------------|
| Sprint 1 | 3-4 days | Foundation + Flask demo |
| Sprint 2 | 1-2 days | PHP demo |
| Sprint 3 | 2-3 days | Kanboard running |
| Sprint 4 | 3-4 days | Native APIs + Notes app |
| **Total** | **10-13 days** | **Full MVP** |

---

## Dependencies to Add

```toml
# ports/servoapp/Cargo.toml
[dependencies]
toml = "0.8"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
rfd = "0.12"           # File dialogs
notify-rust = "4"      # Notifications
arboard = "3"          # Clipboard

# Shared from servo
servo = { path = "../../components/servo" }
embedder_traits = { path = "../../components/shared/embedder" }
# ... other servo dependencies
```

---

## Running the Examples

After implementation, usage will be:

```bash
# Build ServoApp
cargo build -p servoapp --release

# Run Flask demo
cd ports/servoapp/examples/hello-flask
servoapp app.toml

# Run Kanboard
cd ports/servoapp/examples/kanboard
servoapp app.toml

# Run Notes app with native integration
cd ports/servoapp/examples/notes-app
servoapp app.toml
```

---

## Future Enhancements (Post-MVP)

1. **CLI Tool**: `servoapp new`, `servoapp run`, `servoapp build`
2. **Hot Reload**: Watch backend files, auto-restart
3. **Packaging**: Create .app/.exe/.AppImage bundles
4. **System Tray**: Background apps with tray icon
5. **Auto-Update**: Built-in update mechanism
6. **Frameless Windows**: Custom title bars
7. **Multi-Window**: Support for multiple windows
8. **IPC**: Direct Rust<->JS communication without HTTP
