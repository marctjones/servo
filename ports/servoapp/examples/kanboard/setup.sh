#!/bin/bash
#
# Setup script for Kanboard ServoApp example
#
# Downloads and configures Kanboard for use with ServoApp.
# Run this once before launching the application.

set -e

# Configuration
KANBOARD_VERSION="1.2.36"
KANBOARD_URL="https://github.com/kanboard/kanboard/archive/refs/tags/v${KANBOARD_VERSION}.tar.gz"
INSTALL_DIR="./kanboard"

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${BLUE}=====================================${NC}"
echo -e "${BLUE}Kanboard Setup for ServoApp${NC}"
echo -e "${BLUE}=====================================${NC}"
echo

# Check dependencies
echo -e "${BLUE}Checking dependencies...${NC}"

if ! command -v php &> /dev/null; then
    echo -e "${YELLOW}PHP not found. Please install PHP:${NC}"
    echo "  Ubuntu/Debian: sudo apt install php php-fpm php-sqlite3 php-mbstring php-gd"
    echo "  macOS: brew install php"
    exit 1
fi

if ! command -v curl &> /dev/null && ! command -v wget &> /dev/null; then
    echo "Please install curl or wget"
    exit 1
fi

echo -e "${GREEN}✓ Dependencies OK${NC}"
echo

# Download Kanboard
if [ -d "$INSTALL_DIR" ]; then
    echo -e "${YELLOW}Kanboard already installed at $INSTALL_DIR${NC}"
    echo "Delete the directory to reinstall:"
    echo "  rm -rf $INSTALL_DIR"
else
    echo -e "${BLUE}Downloading Kanboard v${KANBOARD_VERSION}...${NC}"

    if command -v curl &> /dev/null; then
        curl -L "$KANBOARD_URL" -o kanboard.tar.gz
    else
        wget "$KANBOARD_URL" -O kanboard.tar.gz
    fi

    echo -e "${BLUE}Extracting...${NC}"
    tar -xzf kanboard.tar.gz
    mv "kanboard-${KANBOARD_VERSION}" "$INSTALL_DIR"
    rm kanboard.tar.gz

    echo -e "${GREEN}✓ Downloaded and extracted${NC}"
fi

echo

# Configure Kanboard
echo -e "${BLUE}Configuring Kanboard...${NC}"

# Create config file
CONFIG_FILE="$INSTALL_DIR/config.php"
if [ ! -f "$CONFIG_FILE" ]; then
    cat > "$CONFIG_FILE" << 'PHPEOF'
<?php

// Kanboard configuration for ServoApp

// Database - SQLite (default, no setup required)
define('DB_DRIVER', 'sqlite');
define('DB_FILENAME', DATA_DIR.DIRECTORY_SEPARATOR.'db.sqlite');

// Base URL - will be accessed via Unix socket
define('KANBOARD_URL', '/');

// Enable public board access (optional)
define('ENABLE_URL_REWRITE', false);

// Disable plugins for simplicity
define('PLUGIN_INSTALLER', false);

// Timezone
define('TIMEZONE', 'UTC');

// Debug mode (disable in production)
define('DEBUG', false);

// Cache
define('CACHE_DRIVER', 'memory');

PHPEOF
    echo -e "${GREEN}✓ Created config.php${NC}"
else
    echo -e "${YELLOW}config.php already exists${NC}"
fi

# Create data directory with proper permissions
DATA_DIR="$INSTALL_DIR/data"
mkdir -p "$DATA_DIR"
chmod 755 "$DATA_DIR"
echo -e "${GREEN}✓ Data directory ready${NC}"

# Create plugins directory
PLUGINS_DIR="$INSTALL_DIR/plugins"
mkdir -p "$PLUGINS_DIR"
echo -e "${GREEN}✓ Plugins directory ready${NC}"

echo
echo -e "${GREEN}=====================================${NC}"
echo -e "${GREEN}✓ Kanboard setup complete!${NC}"
echo -e "${GREEN}=====================================${NC}"
echo
echo -e "To run Kanboard with ServoApp:"
echo -e "  ${BLUE}servoapp app.toml${NC}"
echo
echo -e "Default login credentials:"
echo -e "  Username: ${YELLOW}admin${NC}"
echo -e "  Password: ${YELLOW}admin${NC}"
echo
echo -e "To test manually:"
echo -e "  ${BLUE}cd kanboard && php-fpm --nodaemonize --fpm-config ../fpm.conf${NC}"
echo -e "  ${BLUE}curl --unix-socket /tmp/kanboard.sock http://localhost/${NC}"
echo
