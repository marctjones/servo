# Hello Flask - ServoApp Demo

A minimal example demonstrating ServoApp's ability to run Flask applications
as native desktop apps using Unix Domain Sockets.

## Prerequisites

```bash
pip install flask gunicorn
```

## Running

```bash
# From this directory
servoapp app.toml

# Or from the servoapp build directory
../../target/debug/servoapp app.toml
```

## Testing Manually

Without ServoApp, you can test the backend directly:

```bash
# Start Gunicorn on Unix socket
cd backend
gunicorn --bind unix:/tmp/hello-flask.sock --workers 1 app:app

# In another terminal, test with curl
curl --unix-socket /tmp/hello-flask.sock http://localhost/
```

## Configuration

See `app.toml` for the ServoApp configuration. Key settings:

- `backend.command` - Command to start Gunicorn
- `backend.socket_path` - Unix socket path
- `window.*` - Window dimensions and title
- `ui.entry_point` - Initial URL path to load
