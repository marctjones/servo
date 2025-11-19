#!/bin/bash
#
# Complete Build and Setup Script for Servo UDS Project
#
# This is the ONE script to set up your entire development environment.
# It handles everything: system dependencies, Rust, Python, and building Servo.
#
# Usage:
#   ./build_and_setup.sh              # Full setup and build (recommended)
#   ./build_and_setup.sh --skip-build # Setup environment only, skip Servo build
#   ./build_and_setup.sh --help       # Show help
#

set -e

# Configuration
SOCKET_DIR="/tmp/servo-sockets"
SOCKET_PATH="$SOCKET_DIR/localhost.sock"
# URL format: http::unix///absolute/path/to/socket.sock/
UDS_URL="http::unix//$SOCKET_PATH/"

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
            echo -e "${CYAN}║${NC}  ${BOLD}Servo UDS Complete Build & Setup Script${NC}    ${CYAN}║${NC}"
            echo -e "${CYAN}╚════════════════════════════════════════════════╝${NC}"
            echo
            echo "The ONE script to set up your complete development environment."
            echo
            echo -e "${BOLD}Usage:${NC}"
            echo "  $0 [OPTIONS]"
            echo
            echo -e "${BOLD}Options:${NC}"
            echo "  --skip-build    Skip Servo build (only setup environment)"
            echo "  --help          Show this help message"
            echo
            echo -e "${BOLD}What this script does:${NC}"
            echo "  1. Installs ALL system dependencies (compilers, libraries, etc.)"
            echo "  2. Installs and configures Rust toolchain"
            echo "  3. Creates Python virtual environment with all dependencies"
            echo "  4. Installs network monitoring tools"
            echo "  5. Builds Servo browser (unless --skip-build)"
            echo "  6. Shows complete usage instructions"
            echo
            echo -e "${BOLD}System Requirements:${NC}"
            echo "  - Ubuntu 20.04+ (or compatible Linux distribution)"
            echo "  - sudo access (for installing system packages)"
            echo "  - ~10GB free disk space"
            echo "  - ~4GB RAM for building"
            echo
            exit 0
            ;;
    esac
done

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Banner
echo -e "${CYAN}╔════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║                                                                ║${NC}"
echo -e "${CYAN}║${NC}      ${BOLD}Servo Unix Domain Socket - Complete Setup${NC}            ${CYAN}║${NC}"
echo -e "${CYAN}║                                                                ║${NC}"
echo -e "${CYAN}╚════════════════════════════════════════════════════════════════╝${NC}"
echo
echo -e "${BOLD}This script will set up your COMPLETE development environment${NC}"
echo -e "including all system dependencies, Rust, Python, and build Servo."
echo

# Check if running on Linux
if [[ ! "$OSTYPE" =~ ^linux ]]; then
    echo -e "${YELLOW}⚠ Warning: This script is designed for Linux (Ubuntu/Debian)${NC}"
    echo "You may need to adjust package names for your distribution"
    read -p "Continue anyway? (y/N) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 1
    fi
fi

# Detect OS version
if [ -f /etc/os-release ]; then
    . /etc/os-release
    echo -e "${BLUE}Detected OS: $NAME $VERSION${NC}"
else
    echo -e "${YELLOW}Could not detect OS version${NC}"
fi
echo

# Confirm before proceeding
echo -e "${YELLOW}This script will install system packages using sudo.${NC}"
read -p "Continue with setup? (y/N) " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "Setup cancelled"
    exit 0
fi
echo

# Step 1: Install System Dependencies
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[1/7] Installing System Dependencies${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

echo -e "${YELLOW}Installing Servo build dependencies...${NC}"
echo -e "${CYAN}(This may take a few minutes)${NC}"

# Update package list
sudo apt-get update -qq

# Install all Servo build dependencies
sudo apt-get install -y \
    git \
    curl \
    build-essential \
    cmake \
    pkg-config \
    libssl-dev \
    libfreetype6-dev \
    libfontconfig1-dev \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxcb-composite0-dev \
    libharfbuzz-dev \
    libglib2.0-dev \
    libgstreamer1.0-dev \
    libgstreamer-plugins-base1.0-dev \
    libgstreamer-plugins-bad1.0-dev \
    gstreamer1.0-plugins-good \
    gstreamer1.0-plugins-bad \
    gstreamer1.0-plugins-ugly \
    gstreamer1.0-libav \
    libegl1-mesa-dev \
    libgl1-mesa-dev \
    libdbus-1-dev \
    libudev-dev \
    llvm-dev \
    libclang-dev \
    clang \
    autoconf2.13 \
    ccache \
    python3 \
    python3-pip \
    python3-venv \
    net-tools \
    iproute2 \
    lsof \
    netcat-openbsd

echo -e "${GREEN}✓ System packages installed${NC}"

# Ubuntu 25.10+ workaround: Create missing libudev.pc file if needed
if [ ! -f /usr/lib/x86_64-linux-gnu/pkgconfig/libudev.pc ]; then
    echo -e "${YELLOW}Creating libudev.pc workaround...${NC}"
    sudo tee /usr/lib/x86_64-linux-gnu/pkgconfig/libudev.pc > /dev/null <<'EOF'
prefix=/usr
exec_prefix=${prefix}
libdir=${exec_prefix}/lib/x86_64-linux-gnu
includedir=${prefix}/include

Name: libudev
Description: libudev - systemd udev library
Version: 257.9
Libs: -L${libdir} -ludev
Cflags: -I${includedir}
EOF
    echo -e "${GREEN}✓ libudev.pc created${NC}"
fi
echo

# Step 2: Install Rust
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[2/7] Installing Rust Toolchain${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

if command_exists rustc && command_exists cargo; then
    echo -e "${GREEN}✓ Rust already installed: $(rustc --version)${NC}"
    echo -e "${GREEN}✓ Cargo: $(cargo --version)${NC}"
else
    echo -e "${YELLOW}Installing Rust...${NC}"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    echo -e "${GREEN}✓ Rust installed${NC}"
fi

# Configure Rust toolchain
echo -e "${YELLOW}Configuring Rust toolchain...${NC}"
rustup default stable
rustup component add rustfmt clippy
echo -e "${GREEN}✓ Rust toolchain configured${NC}"
echo

# Step 3: Setup Python Environment
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[3/7] Setting Up Python Environment${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

if command_exists python3; then
    echo -e "${GREEN}✓ Python: $(python3 --version)${NC}"
else
    echo -e "${RED}✗ Python3 not found (should have been installed)${NC}"
    exit 1
fi

# Create virtual environment
if [ ! -d "venv" ]; then
    echo -e "${YELLOW}Creating Python virtual environment...${NC}"
    python3 -m venv venv
    echo -e "${GREEN}✓ Virtual environment created${NC}"
else
    echo -e "${GREEN}✓ Virtual environment already exists${NC}"
fi

# Install Python dependencies
source venv/bin/activate
echo -e "${YELLOW}Installing Python dependencies...${NC}"
pip install -q --upgrade pip
pip install -q flask gunicorn requests requests-unixsocket
deactivate

echo -e "${GREEN}✓ Python dependencies installed in ./venv${NC}"
echo

# Step 4: Verify Tools
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[4/7] Verifying Development Tools${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

tools_ok=true

# Check essential tools
for tool in git curl pkg-config cmake clang python3 cargo rustc; do
    if command_exists "$tool"; then
        echo -e "${GREEN}✓ $tool${NC}"
    else
        echo -e "${RED}✗ $tool not found${NC}"
        tools_ok=false
    fi
done

# Check network tools
for tool in ss lsof curl; do
    if command_exists "$tool"; then
        echo -e "${GREEN}✓ $tool (network monitoring)${NC}"
    fi
done

if [ "$tools_ok" = false ]; then
    echo -e "${RED}✗ Some essential tools are missing${NC}"
    exit 1
fi
echo

# Step 5: Check Python packages
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[5/7] Verifying Python Packages${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

source venv/bin/activate
python_ok=true

for package in flask gunicorn requests; do
    if python -c "import $package" 2>/dev/null; then
        version=$(python -c "import $package; print($package.__version__)" 2>/dev/null || echo "unknown")
        echo -e "${GREEN}✓ $package ($version)${NC}"
    else
        echo -e "${RED}✗ $package not found${NC}"
        python_ok=false
    fi
done

deactivate

if [ "$python_ok" = false ]; then
    echo -e "${RED}✗ Some Python packages are missing${NC}"
    exit 1
fi
echo

# Step 6: Build Servo
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[6/7] Building Servo Browser${NC}"
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"

if [ "$SKIP_BUILD" = true ]; then
    echo -e "${YELLOW}⚠ Skipping Servo build (--skip-build flag)${NC}"

    # Check if Servo is already built
    if [ -f "target/debug/servo" ] || [ -f "target/release/servo" ]; then
        echo -e "${GREEN}✓ Servo binary found (already built)${NC}"
    else
        echo -e "${YELLOW}⚠ Servo binary not found. You'll need to build it later.${NC}"
        echo -e "${CYAN}Run: ./mach build -d${NC}"
    fi
else
    # Check if Servo is already built
    if [ -f "target/debug/servo" ] || [ -f "target/release/servo" ]; then
        echo -e "${GREEN}✓ Servo binary already exists${NC}"
        echo -e "${YELLOW}To rebuild from scratch, run: cargo clean && ./mach build -d${NC}"
    else
        echo -e "${YELLOW}Building Servo in debug mode...${NC}"
        echo -e "${CYAN}(First build may take 15-30 minutes depending on your hardware)${NC}"
        echo

        if ./mach build -d; then
            echo
            echo -e "${GREEN}✓ Servo built successfully!${NC}"

            # Show binary info
            if [ -f "target/debug/servo" ]; then
                size=$(du -h target/debug/servo | cut -f1)
                echo -e "${GREEN}  Binary: target/debug/servo (${size})${NC}"
            fi
        else
            echo
            echo -e "${RED}✗ Servo build failed${NC}"
            echo -e "${YELLOW}Check the error messages above for details.${NC}"
            exit 1
        fi
    fi
fi
echo

# Step 7: Final Verification
echo -e "${BLUE}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}[7/7] Final Verification${NC}"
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
    echo -e "${YELLOW}⚠ Servo binary not found (build was skipped or failed)${NC}"
fi

echo -e "${GREEN}✓ Python virtual environment: venv/${NC}"
echo -e "${GREEN}✓ Socket directory configured: $SOCKET_DIR${NC}"
echo -e "${GREEN}✓ All dependencies installed${NC}"
echo

# Success!
echo -e "${GREEN}╔════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║                                                                ║${NC}"
echo -e "${GREEN}║${NC}              ${BOLD}✓ SETUP COMPLETE! 🚀${NC}                           ${GREEN}║${NC}"
echo -e "${GREEN}║                                                                ║${NC}"
echo -e "${GREEN}╚════════════════════════════════════════════════════════════════╝${NC}"
echo

# Show usage instructions
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}HOW TO USE - Quick Start Guide${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "${MAGENTA}${BOLD}Step 1:${NC} Start the UDS Server"
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo -e "Open Terminal 1 and run:"
echo
echo -e "  ${GREEN}source venv/bin/activate${NC}  ${CYAN}# Activate Python environment${NC}"
echo -e "  ${GREEN}./start_uds_server.sh${NC}"
echo
echo -e "The server will:"
echo -e "  • Start on Unix socket: ${YELLOW}$SOCKET_PATH${NC}"
echo -e "  • Show detailed connection debugging info"
echo -e "  • Display HTTP headers and request details"
echo
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${MAGENTA}${BOLD}Step 2:${NC} Test with curl (optional)"
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo -e "Open Terminal 2 and test:"
echo
echo -e "  ${BLUE}curl --unix-socket $SOCKET_PATH http://localhost/${NC}"
echo
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${MAGENTA}${BOLD}Step 3:${NC} Launch Servo Browser"
echo -e "${CYAN}────────────────────────────────────────────────────────────────${NC}"
echo -e "Open Terminal 3 and run:"
echo
echo -e "  ${GREEN}export RUST_LOG=net=debug${NC}  ${CYAN}# Enable detailed logging${NC}"
if [ -n "$SERVO_BIN" ]; then
    echo -e "  ${GREEN}$SERVO_BIN $UDS_URL${NC}"
    echo
    echo -e "Or use the launcher script:"
    echo
fi
echo -e "  ${GREEN}./launch_servo.sh${NC}"
echo
echo -e "Then type this URL in Servo's address bar:"
echo
echo -e "  ${YELLOW}${BOLD}$UDS_URL${NC}"
echo
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo

echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}DEBUGGING OUTPUT${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "${BOLD}Server Terminal Output:${NC}"
echo -e "  • Timestamp of each connection"
echo -e "  • HTTP method (GET, POST, etc.)"
echo -e "  • Request path and query string"
echo -e "  • All HTTP headers with values"
echo
echo -e "${BOLD}Servo Terminal Output (with RUST_LOG=net=debug):${NC}"
echo -e "  • TransportUrl parsing: '$UDS_URL'"
echo -e "  • Socket path resolution: localhost → $SOCKET_PATH"
echo -e "  • Connection establishment to Unix socket"
echo -e "  • HTTP request/response data transfer"
echo
echo -e "${BOLD}Servo Browser Window:${NC}"
echo -e "  • Success banner confirming UDS connection"
echo -e "  • HTTP request details table (method, path, query)"
echo -e "  • All HTTP headers table"
echo -e "  • Test links to try different endpoints"
echo
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo

echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo -e "${BOLD}MORE RESOURCES${NC}"
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo
echo -e "${GREEN}./show_demo_commands.sh${NC}"
echo -e "  → Complete testing guide with all commands and URLs"
echo
echo -e "${GREEN}./interactive_demo.sh${NC}"
echo -e "  → Automated demo (starts server + launches Servo)"
echo
echo -e "${GREEN}./run_all_tests.sh${NC}"
echo -e "  → Run all tests to verify everything works"
echo
echo -e "${GREEN}./verify_no_tcp.sh${NC}"
echo -e "  → Verify no TCP connections (only UDS)"
echo
echo -e "${CYAN}════════════════════════════════════════════════════════════════${NC}"
echo

echo -e "${BOLD}${GREEN}Environment ready! Happy coding! 🎉${NC}"
echo
