# Kanboard - ServoApp Real-World Example

This example demonstrates running [Kanboard](https://kanboard.org/), a popular
open-source Kanban project management tool, as a native desktop application.

Kanboard is an excellent test case because:
- It's a real production application used by thousands
- Uses SQLite by default (no database server needed)
- Written in PHP
- Self-contained and easy to deploy

## Prerequisites

PHP with required extensions:

```bash
# Ubuntu/Debian
sudo apt install php php-fpm php-sqlite3 php-mbstring php-gd php-xml

# macOS
brew install php

# Fedora
sudo dnf install php php-fpm php-pdo php-mbstring php-gd php-xml
```

## Setup

Run the setup script to download and configure Kanboard:

```bash
./setup.sh
```

This will:
1. Download Kanboard from GitHub
2. Create the configuration file
3. Set up data directories

## Running

```bash
# From this directory
servoapp app.toml

# Or from the servoapp build directory
../../target/debug/servoapp app.toml
```

## Default Login

- **Username**: admin
- **Password**: admin

(Change this after first login!)

## Testing Manually

```bash
# Start PHP-FPM
cd kanboard
php-fpm --nodaemonize --fpm-config ../fpm.conf

# In another terminal
curl --unix-socket /tmp/kanboard.sock http://localhost/
```

## Features

Once running, you can:
- Create projects and boards
- Add tasks with drag-and-drop
- Track time and progress
- Generate reports
- All data stored locally in SQLite

## Configuration

- `app.toml` - ServoApp configuration
- `fpm.conf` - PHP-FPM settings
- `kanboard/config.php` - Kanboard settings (created by setup.sh)

## Data Location

All Kanboard data is stored in:
- `kanboard/data/db.sqlite` - SQLite database
- `kanboard/data/files/` - Uploaded files

## Troubleshooting

**Socket permission errors:**
```bash
chmod 666 /tmp/kanboard.sock
```

**PHP extension errors:**
```bash
php -m | grep -E "(sqlite|pdo|mbstring|gd)"
```

**Database errors:**
```bash
rm kanboard/data/db.sqlite
# Re-run the app to create fresh database
```
