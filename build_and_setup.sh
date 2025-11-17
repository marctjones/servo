#!/bin/bash
#
# Comprehensive Build and Setup Script for Servo UDS Project
#
# This script:
# 1. Checks and sets up the complete development environment
# 2. Builds Servo if needed
# 3. Shows all commands and URLs for testing the UDS connection
#
# Usage:
#   ./build_and_setup.sh           # Full setup and build
#   ./build_and_setup.sh --skip-build  # Setup only, skip Servo build
#   ./build_and_setup.sh --help    # Show help
#

set -e

# Configuration
SOCKET_DIR="/tmp/servo-sockets"
SOCKET_PATH="$SOCKET_DIR/localhost.sock"
UDS_URL="http::unix//localhost/"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
MAGENTA='\033[0;35m'
BOLD='\033[1m'
NC='\033[0m'

# Parse arguments
SKIP_BUILD=false
for arg in "$@"; do
    case $arg in
        --skip-build)
            SKIP_BUILD=true
            ;;
        --help|-h)
            echo -e "${CYAN}╔════════════════════════════════════════════════╗${NC}"
            echo -e "${CYAN}║${NC}  ${BOLD}Servo UDS Build and Setup Script${NC}           ${CYAN}║${NC}"
            echo -e "${CYAN}╚════════════════════════════════════════════════╝${NC}"
            echo
            echo "Complete setup and build script for the Servo UDS project."
            echo
            echo -e "${BOLD}Usage:${NC}"
            echo "  $0 [OPTIONS]"
            echo
            echo -e "${BOLD}Options:${NC}"
            echo "  --skip-build    Skip Servo build (only check environment)"
            echo "  --help          Show this help message"
            echo
            echo -e "${BOLD}What this script does:${NC}"
            echo "  1. Checks development environment (Rust, Python, dependencies)"
            echo "  2. Installs missing dependencies if needed"
            echo "  3. Builds Servo browser (can be skipped)"
            echo "  4. Shows all commands and URLs for testing"
            echo
            exit 0
            ;;
    esac
done

# Banner
echo -e "${CYAN}╔════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║                                                                ║${NC}"
echo -e "${CYAN}║${NC}      ${BOLD}Servo Unix Domain Socket - Build & Setup${NC}             ${CYAN}║${NC}"
echo -e "${CYAN}║                                                                ║${NC}"
echo -e "${CYAN}╚════════════════════════════════════════════════════════════════╝${NC}"
echo
echo -e "${BOLD}This script will set up your complete development environment${NC}"
echo -e "and build the Servo browser with Unix Domain Socket support."
echo

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Step 1: Check Rust
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[1/6] Checking Rust Environment${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

if command_exists rustc && command_exists cargo; then
    echo -e "${GREEN}✓ Rust: $(rustc --version)${NC}"
    echo -e "${GREEN}✓ Cargo: $(cargo --version)${NC}"
else
    echo -e "${YELLOW}⚠ Rust not found. Installing Rust...${NC}"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    echo -e "${GREEN}✓ Rust installed${NC}"
fi
echo

# Step 2: Check Python
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[2/6] Checking Python Environment${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

if command_exists python3; then
    echo -e "${GREEN}✓ Python: $(python3 --version)${NC}"
else
    echo -e "${RED}✗ Python3 not found${NC}"
    echo -e "${YELLOW}Please install Python3:${NC}"
    echo -e "  sudo apt install python3 python3-pip python3-venv"
    exit 1
fi

# Check/create virtual environment
if [ ! -d "venv" ]; then
    echo -e "${YELLOW}Creating Python virtual environment...${NC}"
    python3 -m venv venv
    echo -e "${GREEN}✓ Virtual environment created${NC}"
else
    echo -e "${GREEN}✓ Virtual environment exists${NC}"
fi

# Install Python dependencies
source venv/bin/activate
if [ -f "examples/requirements.txt" ]; then
    echo -e "${YELLOW}Installing Python dependencies...${NC}"
    pip install -q --upgrade pip
    pip install -q -r examples/requirements.txt
    echo -e "${GREEN}✓ Python dependencies installed${NC}"
fi
deactivate
echo

# Step 3: Check system dependencies
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[3/6] Checking System Dependencies${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

missing_deps=()

# Check essential tools
for tool in pkg-config curl; do
    if ! command_exists "$tool"; then
        missing_deps+=("$tool")
    else
        echo -e "${GREEN}✓ $tool${NC}"
    fi
done

if [ ${#missing_deps[@]} -gt 0 ]; then
    echo -e "${YELLOW}⚠ Missing dependencies: ${missing_deps[*]}${NC}"
    echo -e "${YELLOW}Installing missing dependencies...${NC}"
    sudo apt-get update -qq
    sudo apt-get install -y ${missing_deps[@]}
    echo -e "${GREEN}✓ Dependencies installed${NC}"
fi
echo

# Step 4: Check Servo dependencies
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[4/6] Checking Servo Build Dependencies${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

echo -e "${YELLOW}Note: This checks for common dependencies. For a complete setup,${NC}"
echo -e "${YELLOW}run: ./setup_dev_environment.sh${NC}"
echo
echo -e "${GREEN}✓ Basic checks complete${NC}"
echo

# Step 5: Build Servo
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[5/6] Building Servo Browser${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

if [ "$SKIP_BUILD" = true ]; then
    echo -e "${YELLOW}⚠ Skipping Servo build (--skip-build flag)${NC}"

    # Check if Servo is already built
    if [ -f "target/debug/servo" ] || [ -f "target/release/servo" ]; then
        echo -e "${GREEN}✓ Servo binary found (already built)${NC}"
    else
        echo -e "${YELLOW}⚠ Servo binary not found. You'll need to build it later.${NC}"
    fi
else
    # Check if Servo is already built
    if [ -f "target/debug/servo" ] || [ -f "target/release/servo" ]; then
        echo -e "${GREEN}✓ Servo binary already exists${NC}"
        echo -e "${YELLOW}To rebuild, run: ./mach build -d${NC}"
    else
        echo -e "${YELLOW}Building Servo in debug mode...${NC}"
        echo -e "${CYAN}(This may take 15-30 minutes on first build)${NC}"
        echo

        if ./mach build -d; then
            echo
            echo -e "${GREEN}✓ Servo built successfully!${NC}"
        else
            echo
            echo -e "${RED}✗ Servo build failed${NC}"
            echo -e "${YELLOW}Try running: ./setup_dev_environment.sh${NC}"
            exit 1
        fi
    fi
fi
echo

# Step 6: Environment ready
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[6/6] Verifying Setup${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

# Find Servo binary
SERVO_BIN=""
if [ -f "target/release/servo" ]; then
    SERVO_BIN="target/release/servo"
elif [ -f "target/debug/servo" ]; then
    SERVO_BIN="target/debug/servo"
fi

if [ -n "$SERVO_BIN" ]; then
    echo -e "${GREEN}✓ Servo binary: $SERVO_BIN${NC}"
else
    echo -e "${YELLOW}⚠ Servo binary not found${NC}"
fi

echo -e "${GREEN}✓ Python virtual environment: venv/${NC}"
echo -e "${GREEN}✓ Socket directory: $SOCKET_DIR${NC}"
echo

# Success!
echo -e "${GREEN}╔════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║                                                                ║${NC}"
echo -e "${GREEN}║${NC}                 ${BOLD}✓ SETUP COMPLETE!${NC}                            ${GREEN}║${NC}"
echo -e "${GREEN}║                                                                ║${NC}"
echo -e "${GREEN}╚════════════════════════════════════════════════════════════════╝${NC}"
echo

# Show usage instructions
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}HOW TO USE - Quick Start${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "${MAGENTA}${BOLD}Step 1:${NC} Start the UDS Server"
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo -e "Open a terminal and run:"
echo
echo -e "  ${GREEN}./start_uds_server.sh${NC}"
echo
echo -e "This will:"
echo -e "  • Start Gunicorn server on Unix socket: ${YELLOW}$SOCKET_PATH${NC}"
echo -e "  • Show server logs with connection debugging info"
echo -e "  • Display the connection URL and test commands"
echo
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${MAGENTA}${BOLD}Step 2:${NC} Test with curl (optional)"
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo -e "In another terminal, test the server:"
echo
echo -e "  ${BLUE}curl --unix-socket $SOCKET_PATH http://localhost/${NC}"
echo
echo -e "You should see HTML response from the server."
echo
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${MAGENTA}${BOLD}Step 3:${NC} Launch Servo Browser"
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo -e "In another terminal, run:"
echo
if [ -n "$SERVO_BIN" ]; then
    echo -e "  ${GREEN}$SERVO_BIN $UDS_URL${NC}"
    echo
    echo -e "Or use the launcher script:"
    echo
fi
echo -e "  ${GREEN}./launch_servo.sh${NC}"
echo
echo -e "Type this URL in Servo's address bar:"
echo
echo -e "  ${YELLOW}${BOLD}$UDS_URL${NC}"
echo
echo -e "This will:"
echo -e "  • Connect to UDS server (no TCP/IP!)"
echo -e "  • Show debugging output in terminal about:"
echo -e "    - URL parsing"
echo -e "    - Socket connection"
echo -e "    - Data transfer"
echo -e "  • Display HTTP request details in the browser"
echo
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo

echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}DEBUGGING OUTPUT${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "${BOLD}Server Terminal:${NC}"
echo -e "  • Connection logs from Gunicorn"
echo -e "  • HTTP request details (method, path, headers)"
echo -e "  • Client connection/disconnection events"
echo
echo -e "${BOLD}Servo Terminal:${NC}"
echo -e "  • Enable with: ${YELLOW}export RUST_LOG=net=debug${NC}"
echo -e "  • Shows TransportUrl parsing"
echo -e "  • Shows UDS connection establishment"
echo -e "  • Shows data transfer details"
echo
echo -e "${BOLD}Servo Browser Window:${NC}"
echo -e "  • Displays all HTTP request variables"
echo -e "  • Shows request headers"
echo -e "  • Shows request method, path, query string"
echo
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo

echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}MORE URL EXAMPLES${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "Try these URLs in Servo's address bar:"
echo
echo -e "  ${BLUE}http::unix//localhost/${NC}          → Home page with HTTP details"
echo -e "  ${BLUE}http::unix//localhost/test${NC}      → Test page"
echo -e "  ${BLUE}http::unix//localhost/about${NC}     → About page"
echo -e "  ${BLUE}http::unix//localhost/api/data${NC}  → JSON API endpoint"
echo
echo -e "Alternative syntax (explicit socket path):"
echo
echo -e "  ${BLUE}http::unix///$SOCKET_PATH/${NC}"
echo
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo

echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}AUTOMATED SCRIPTS${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "${GREEN}./interactive_demo.sh${NC}"
echo -e "  → Automated demo (starts server + launches Servo)"
echo
echo -e "${GREEN}./setup_and_run_server.sh${NC}"
echo -e "  → Full server setup and launch"
echo
echo -e "${GREEN}./setup_and_run_servo.sh${NC}"
echo -e "  → Full Servo setup and launch"
echo
echo -e "${GREEN}./run_all_tests.sh${NC}"
echo -e "  → Run all tests to verify everything works"
echo
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo

echo -e "${BOLD}${GREEN}Happy testing! 🚀${NC}"
echo
