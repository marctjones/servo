# ServoNotes - Native Integration Demo

A desktop notes application demonstrating ServoApp's native integration
capabilities. Unlike regular web apps, ServoNotes can:

- Open native file dialogs
- Save files to the filesystem
- Read/write system clipboard
- Show system notifications

## Prerequisites

```bash
# Python dependencies
pip install flask gunicorn

# Linux - for native features
sudo apt install zenity xclip libnotify-bin

# macOS - native features work out of the box
```

## Running

```bash
# From this directory
servoapp app.toml

# Or from the servoapp build directory
../../target/debug/servoapp app.toml
```

## Features

### Native File Dialogs
- **Open**: Click "Open" to select a text file from your system
- **Save**: Click "Save" to save current note to a file

### System Clipboard
- **Copy**: Copy note content to system clipboard
- **Paste**: Paste from system clipboard into note

### System Notifications
- Automatic notifications when files are opened/saved

## Architecture

```
+-------------------+       +-------------------+
|   Servo Browser   |       |   Flask Backend   |
|                   |       |                   |
|  JavaScript UI    | <---> |  Native APIs      |
|                   |  UDS  |  - File dialogs   |
|                   |       |  - Clipboard      |
|                   |       |  - Notifications  |
+-------------------+       +-------------------+
```

The backend provides HTTP endpoints that bridge web UI to native system
features. This allows the app to have capabilities beyond normal web apps
while still using familiar web technologies for the UI.

## Native API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/api/native/file-dialog/open` | POST | Open file picker |
| `/api/native/file-dialog/save` | POST | Save file dialog |
| `/api/native/clipboard/read` | GET | Read from clipboard |
| `/api/native/clipboard/write` | POST | Write to clipboard |
| `/api/native/notification` | POST | Show notification |

## Platform Support

| Feature | Linux | macOS |
|---------|-------|-------|
| File Dialogs | zenity | osascript |
| Clipboard | xclip | pbcopy/pbpaste |
| Notifications | notify-send | osascript |

## Testing Manually

```bash
# Start the backend
cd backend
gunicorn --bind unix:/tmp/notes-app.sock --workers 1 app:app

# Test API endpoints
curl --unix-socket /tmp/notes-app.sock http://localhost/
curl --unix-socket /tmp/notes-app.sock http://localhost/api/notes
curl --unix-socket /tmp/notes-app.sock http://localhost/health
```

## Future Improvements

In a full ServoApp implementation, these native APIs would be provided
by Servo itself rather than the backend, allowing for:

- Better performance (no backend roundtrip)
- Consistent API across all backends
- Direct integration with window management
