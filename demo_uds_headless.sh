#!/bin/bash
#
# Headless Demo: Servo Unix Domain Socket Connections
#
# This script demonstrates Servo connecting to a UDS server
# in headless mode (no GUI required).
#
# Usage:
#   ./demo_uds_headless.sh [socket_path] [url_path]
#
# Examples:
#   ./demo_uds_headless.sh                           # Uses default socket
#   ./demo_uds_headless.sh /var/run/docker.sock      # Custom socket
#   ./demo_uds_headless.sh /tmp/app.sock /api/data   # Custom socket and path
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
DEFAULT_SOCKET_DIR="/tmp/servo-demo"
DEFAULT_SOCKET_PATH="$DEFAULT_SOCKET_DIR/demo.sock"
OUTPUT_DIR="/tmp/servo-demo-output"

# Parse arguments
SOCKET_PATH="${1:-$DEFAULT_SOCKET_PATH}"
URL_PATH="${2:-/}"
USE_BUILTIN_SERVER=false

if [ "$SOCKET_PATH" = "$DEFAULT_SOCKET_PATH" ]; then
    USE_BUILTIN_SERVER=true
fi

echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  ${BOLD}Servo UDS Headless Demo${NC}"
echo -e "${CYAN}================================================${NC}"
echo
echo -e "Socket: ${GREEN}$SOCKET_PATH${NC}"
echo -e "Path:   ${GREEN}$URL_PATH${NC}"
echo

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
    mkdir -p "$OUTPUT_DIR"

    cd examples
    gunicorn \
        --bind "unix:$SOCKET_PATH" \
        --workers 1 \
        --log-level error \
        --daemon \
        --pid /tmp/servo-demo-gunicorn.pid \
        unix_socket_server:app
    cd ..

    GUNICORN_PID=$(cat /tmp/servo-demo-gunicorn.pid 2>/dev/null)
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
# Note: For absolute paths, we use http::unix//path (the path already starts with /)
if [[ "$SOCKET_PATH" == /* ]]; then
    # Absolute path - URL becomes http::unix///path/to/socket/url_path
    UDS_URL="http::unix//$SOCKET_PATH$URL_PATH"
else
    # Relative path - URL becomes http::unix//relative/path/url_path
    UDS_URL="http::unix//$SOCKET_PATH$URL_PATH"
fi

OUTPUT_FILE="$OUTPUT_DIR/screenshot_$(date +%s).png"

echo -e "${BLUE}Running Servo in headless mode...${NC}"
echo
echo -e "  URL:    ${CYAN}$UDS_URL${NC}"
echo -e "  Output: ${CYAN}$OUTPUT_FILE${NC}"
echo

# Run Servo
echo -e "${YELLOW}--- Servo Output ---${NC}"
timeout 30 "$SERVO_BIN" \
    -z \
    -x \
    -o "$OUTPUT_FILE" \
    "$UDS_URL" 2>&1 | grep -v "^$" | head -50

echo -e "${YELLOW}--- End Output ---${NC}"
echo

# Check result
if [ -f "$OUTPUT_FILE" ]; then
    SIZE=$(stat -c%s "$OUTPUT_FILE" 2>/dev/null || stat -f%z "$OUTPUT_FILE" 2>/dev/null || echo "0")
    echo -e "${GREEN}SUCCESS!${NC}"
    echo
    echo -e "Screenshot: $OUTPUT_FILE"
    echo -e "Size: $SIZE bytes"

    if [ "$SIZE" -lt 1000 ]; then
        echo -e "${YELLOW}Warning: Screenshot may be blank or incomplete${NC}"
    fi
else
    echo -e "${RED}FAILED${NC}"
    echo
    echo "No screenshot was created. Check the Servo output above for errors."
    exit 1
fi

echo
echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  Demo Complete${NC}"
echo -e "${CYAN}================================================${NC}"
