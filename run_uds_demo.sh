#!/bin/bash
#
# Run UDS Demo - All-in-One Script
#
# This script does everything needed to run the UDS demo:
# 1. Sets up Python virtual environment
# 2. Starts the Unix socket server
# 3. Launches Servo browser
# 4. Cleans up on exit
#
# Usage:
#   ./run_uds_demo.sh              # Run in GUI mode
#   ./run_uds_demo.sh --headless   # Run in headless mode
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
SOCKET_DIR="/tmp/servo-sockets"
SOCKET_PATH="$SOCKET_DIR/localhost.sock"
# URL format: http::unix///absolute/path/to/socket.sock/
# Three slashes for absolute paths (like file:/// URLs)
UDS_URL="http::unix//$SOCKET_PATH/"
SERVER_PID=""
MODE="gui"

# Parse arguments
while [ $# -gt 0 ]; do
    case "$1" in
        --headless|-z)
            MODE="headless"
            shift
            ;;
        --help|-h)
            echo -e "${BOLD}UDS Demo Runner${NC}"
            echo
            echo "Usage: $0 [OPTIONS]"
            echo
            echo "Options:"
            echo "  --headless    Run in headless mode (screenshot only)"
            echo "  --help        Show this help"
            echo
            echo "This script will:"
            echo "  1. Setup Python environment"
            echo "  2. Start Unix socket server"
            echo "  3. Launch Servo browser"
            echo "  4. Clean up on exit"
            exit 0
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            exit 1
            ;;
    esac
done

# Cleanup function
cleanup() {
    echo
    echo -e "${YELLOW}Cleaning up...${NC}"

    if [ -n "$SERVER_PID" ]; then
        echo -e "  Stopping server (PID: $SERVER_PID)..."
        kill "$SERVER_PID" 2>/dev/null || true
        wait "$SERVER_PID" 2>/dev/null || true
    fi

    rm -f "$SOCKET_PATH"
    echo -e "${GREEN}✓ Cleanup complete${NC}"
}

trap cleanup EXIT INT TERM

echo -e "${CYAN}╔════════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║${NC}  ${BOLD}Servo UDS Demo${NC}                             ${CYAN}║${NC}"
echo -e "${CYAN}╚════════════════════════════════════════════════╝${NC}"
echo

# Step 1: Setup Python environment
echo -e "${BLUE}[1/3] Setting up Python environment...${NC}"

if ! command -v python3 >/dev/null 2>&1; then
    echo -e "${RED}Error: Python3 not found${NC}"
    echo "Install with: sudo apt install python3 python3-pip python3-venv"
    exit 1
fi

if [ ! -d "venv" ]; then
    echo "  Creating virtual environment..."
    python3 -m venv venv
fi

source venv/bin/activate

if [ -f "examples/requirements.txt" ]; then
    echo "  Installing dependencies..."
    pip3 install -q -r examples/requirements.txt
else
    pip3 install -q gunicorn flask
fi

echo -e "${GREEN}✓ Python environment ready${NC}"
echo

# Step 2: Start UDS server
echo -e "${BLUE}[2/3] Starting Unix socket server...${NC}"

mkdir -p "$SOCKET_DIR"
rm -f "$SOCKET_PATH"

# Start server in background
cd examples
FLASK_APP=unix_socket_server.py gunicorn \
    --bind "unix:$SOCKET_PATH" \
    --workers 1 \
    --access-logfile - \
    --error-logfile - \
    unix_socket_server:app &
SERVER_PID=$!
cd ..

# Wait for socket to be ready
echo "  Waiting for server to start..."
for i in {1..10}; do
    if [ -S "$SOCKET_PATH" ]; then
        break
    fi
    sleep 0.5
done

if [ ! -S "$SOCKET_PATH" ]; then
    echo -e "${RED}Error: Server failed to start${NC}"
    exit 1
fi

echo -e "${GREEN}✓ Server running (PID: $SERVER_PID)${NC}"
echo -e "  Socket: ${CYAN}$SOCKET_PATH${NC}"
echo
echo -e "${YELLOW}Server is ready! Use this URL in Servo:${NC}"
echo -e "  ${GREEN}${BOLD}$UDS_URL${NC}"
echo

# Step 3: Launch Servo
echo -e "${BLUE}[3/3] Launching Servo...${NC}"

if [ "$MODE" = "headless" ]; then
    ./launch_servo.sh --headless "$UDS_URL"
else
    echo -e "${YELLOW}Tips:${NC}"
    echo -e "  • The address bar accepts extended URL syntax"
    echo -e "  • Try: ${GREEN}http::unix//${SOCKET_PATH}/test${NC}"
    echo -e "  • Try: ${GREEN}http::unix//${SOCKET_PATH}/about${NC}"
    echo -e "  • Press Ctrl+C to exit"
    echo
    ./launch_servo.sh "$UDS_URL"
fi

echo
echo -e "${GREEN}✓ Demo complete${NC}"
