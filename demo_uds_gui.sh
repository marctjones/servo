#!/bin/bash
#
# GUI Demo: Servo Unix Domain Socket Connections
#
# This script demonstrates Servo connecting to a UDS server
# with a full graphical interface.
#
# REQUIRES: A display (X11 or Wayland)
#
# Usage:
#   ./demo_uds_gui.sh [socket_path] [url_path]
#
# Examples:
#   ./demo_uds_gui.sh                              # Uses default socket
#   ./demo_uds_gui.sh /var/run/docker.sock         # Custom socket
#   ./demo_uds_gui.sh /tmp/app.sock /api/data      # Custom socket and path
#

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# Configuration
DEFAULT_SOCKET_DIR="/tmp/servo-gui-demo"
DEFAULT_SOCKET_PATH="$DEFAULT_SOCKET_DIR/demo.sock"

# Parse arguments
SOCKET_PATH="${1:-$DEFAULT_SOCKET_PATH}"
URL_PATH="${2:-/}"
USE_BUILTIN_SERVER=false

if [ "$SOCKET_PATH" = "$DEFAULT_SOCKET_PATH" ]; then
    USE_BUILTIN_SERVER=true
fi

echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  ${BOLD}Servo UDS GUI Demo${NC}"
echo -e "${CYAN}================================================${NC}"
echo
echo -e "Socket: ${GREEN}$SOCKET_PATH${NC}"
echo -e "Path:   ${GREEN}$URL_PATH${NC}"
echo

# Check for display
if [ -z "$DISPLAY" ] && [ -z "$WAYLAND_DISPLAY" ]; then
    echo -e "${RED}Error: No display found${NC}"
    echo
    echo "This demo requires a graphical display."
    echo "For headless operation, use: ./demo_uds_headless.sh"
    exit 1
fi

# Cleanup function
cleanup() {
    if [ "$USE_BUILTIN_SERVER" = true ] && [ -n "$GUNICORN_PID" ]; then
        echo
        echo -e "${YELLOW}Stopping demo server...${NC}"
        kill "$GUNICORN_PID" 2>/dev/null || true
        wait "$GUNICORN_PID" 2>/dev/null || true
        rm -rf "$DEFAULT_SOCKET_DIR"
    fi
}

trap cleanup EXIT INT TERM

# Start built-in server if using default socket
if [ "$USE_BUILTIN_SERVER" = true ]; then
    echo -e "${BLUE}Starting demo server...${NC}"
    mkdir -p "$DEFAULT_SOCKET_DIR"

    cd examples
    gunicorn \
        --bind "unix:$SOCKET_PATH" \
        --workers 1 \
        --log-level warning \
        --daemon \
        --pid /tmp/servo-gui-demo-gunicorn.pid \
        unix_socket_server:app
    cd ..

    GUNICORN_PID=$(cat /tmp/servo-gui-demo-gunicorn.pid 2>/dev/null)
    sleep 2

    if [ -S "$SOCKET_PATH" ]; then
        echo -e "${GREEN}Server ready${NC}"
    else
        echo -e "${RED}Failed to start server${NC}"
        exit 1
    fi
    echo
fi

# Check socket exists
if [ ! -S "$SOCKET_PATH" ]; then
    echo -e "${RED}Error: Socket not found: $SOCKET_PATH${NC}"
    echo
    echo "Make sure your UDS server is running and the socket path is correct."
    exit 1
fi

# Find Servo binary
SERVO_BIN=""
if [ -f "target/release/servo" ]; then
    SERVO_BIN="target/release/servo"
elif [ -f "target/debug/servo" ]; then
    SERVO_BIN="target/debug/servo"
else
    echo -e "${YELLOW}Servo not built. Building now...${NC}"
    ./mach build --dev 2>&1 | tail -10
    SERVO_BIN="target/debug/servo"
fi

if [ ! -f "$SERVO_BIN" ]; then
    echo -e "${RED}Servo binary not found${NC}"
    exit 1
fi

# Construct URL
if [[ "$SOCKET_PATH" == /* ]]; then
    UDS_URL="http::unix//$SOCKET_PATH$URL_PATH"
else
    UDS_URL="http::unix//$SOCKET_PATH$URL_PATH"
fi

echo -e "${BLUE}Launching Servo with GUI...${NC}"
echo
echo -e "  URL: ${CYAN}$UDS_URL${NC}"
echo
echo -e "${YELLOW}The browser window will open.${NC}"
echo -e "${YELLOW}Close the window when done.${NC}"
echo

# Show URLs to try
echo -e "${BLUE}URLs you can try in the browser:${NC}"
if [[ "$SOCKET_PATH" == /* ]]; then
    echo -e "  ${CYAN}http::unix//$SOCKET_PATH/${NC}           - Home page"
    echo -e "  ${CYAN}http::unix//$SOCKET_PATH/test${NC}       - Test page"
    echo -e "  ${CYAN}http::unix//$SOCKET_PATH/about${NC}      - About page"
    echo -e "  ${CYAN}http::unix//$SOCKET_PATH/api/data${NC}   - JSON API"
else
    echo -e "  ${CYAN}http::unix//$SOCKET_PATH/${NC}"
fi
echo

# Run Servo with GUI
"$SERVO_BIN" "$UDS_URL"

echo
echo -e "${GREEN}Demo complete${NC}"
