# Hello PHP - ServoApp Demo

A minimal example demonstrating ServoApp's ability to run PHP applications
as native desktop apps using Unix Domain Sockets.

## Prerequisites

PHP-FPM must be installed:

```bash
# Ubuntu/Debian
sudo apt install php-fpm

# macOS
brew install php

# Fedora
sudo dnf install php-fpm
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
# Start PHP-FPM on Unix socket
cd backend
php-fpm --nodaemonize --fpm-config fpm.conf

# In another terminal, test with curl
curl --unix-socket /tmp/hello-php.sock http://localhost/index.php
curl --unix-socket /tmp/hello-php.sock http://localhost/api/info
```

## Configuration

See `app.toml` for the ServoApp configuration. Key settings:

- `backend.command` - Command to start PHP-FPM
- `backend.socket_path` - Unix socket path
- `window.*` - Window dimensions and title
- `ui.entry_point` - Initial URL path to load (`/index.php`)

## Note on PHP-FPM

PHP-FPM is the standard way to run PHP applications with Unix sockets.
It's what nginx and other web servers use to communicate with PHP.

The `fpm.conf` file configures:
- Socket path and permissions
- Number of worker processes
- Error logging to stderr (captured by ServoApp)
