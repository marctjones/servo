#!/bin/bash
#
# Simple Servo Launcher
#
# Launches Servo with the specified URL (supports extended URL spec for Unix sockets).
# Falls back to IETF standard URLs for TCP connections.
#
# Usage:
#   ./launch_servo.sh "http::unix//localhost/"
#   ./launch_servo.sh "http::unix///tmp/socket.sock/page"
#   ./launch_servo.sh "https://www.example.com"  # TCP fallback
#   ./launch_servo.sh --headless "http::unix//localhost/"
#

set -e

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# Configuration
DEFAULT_URL="http::unix//localhost/"
MODE="gui"
URL=""

# Parse arguments
while [ $# -gt 0 ]; do
    case "$1" in
        --headless|-z)
            MODE="headless"
            shift
            ;;
        --help|-h)
            echo "Usage: $0 [OPTIONS] [URL]"
            echo
            echo "Options:"
            echo "  --headless    Run in headless mode (screenshot)"
            echo "  --help        Show this help"
            echo
            echo "URL Formats:"
            echo "  Extended URL spec (Unix sockets):"
            echo "    http::unix//localhost/         - Use /tmp/servo-sockets/localhost.sock"
            echo "    http::unix///tmp/app.sock/     - Use explicit socket path"
            echo
            echo "  IETF standard (TCP):"
            echo "    http://example.com/            - Standard TCP connection"
            echo
            exit 0
            ;;
        *)
            URL="$1"
            shift
            ;;
    esac
done

# Set default URL if not provided
if [ -z "$URL" ]; then
    URL="$DEFAULT_URL"
fi

# Find Servo binary
find_servo() {
    if [ -f "target/release/servo" ]; then
        echo "target/release/servo"
    elif [ -f "target/debug/servo" ]; then
        echo "target/debug/servo"
    else
        echo -e "${RED}Error: Servo binary not found${NC}" >&2
        echo -e "Build Servo first: ${CYAN}./build_and_setup.sh${NC}" >&2
        exit 1
    fi
}

SERVO_BIN=$(find_servo)

echo -e "${GREEN}Launching Servo...${NC}"
echo -e "  Binary: ${CYAN}$SERVO_BIN${NC}"
echo -e "  URL:    ${CYAN}$URL${NC}"
echo

# Set debug logging
export RUST_LOG="${RUST_LOG:-net=debug}"

if [ "$MODE" = "headless" ]; then
    SCREENSHOT="/tmp/servo-screenshot-$(date +%s).png"
    echo -e "${YELLOW}Headless mode - saving screenshot to: $SCREENSHOT${NC}"
    "$SERVO_BIN" -z -x -o "$SCREENSHOT" "$URL"
    echo -e "${GREEN}Screenshot saved: $SCREENSHOT${NC}"
else
    "$SERVO_BIN" "$URL"
fi
