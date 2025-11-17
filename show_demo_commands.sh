#!/bin/bash
#
# Show Demo Commands - Complete Testing Guide
#
# This script displays all commands and information needed to test
# the Servo Unix Domain Socket implementation, including:
# - UDS server address
# - curl test commands
# - Servo launch commands with URLs
# - Expected debugging output
#
# Usage:
#   ./show_demo_commands.sh
#

# Configuration
SOCKET_DIR="${SERVO_SOCKET_DIR:-/tmp/servo-sockets}"
SOCKET_PATH="$SOCKET_DIR/localhost.sock"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
MAGENTA='\033[0;35m'
WHITE='\033[1;37m'
BOLD='\033[1m'
NC='\033[0m'

# Clear screen for better presentation
clear

# Banner
echo -e "${CYAN}╔════════════════════════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║                                                                ║${NC}"
echo -e "${CYAN}║${NC}      ${BOLD}${WHITE}Servo UDS - Complete Testing Guide${NC}                   ${CYAN}║${NC}"
echo -e "${CYAN}║                                                                ║${NC}"
echo -e "${CYAN}╚════════════════════════════════════════════════════════════════╝${NC}"
echo
echo -e "${WHITE}This guide shows all commands to test the Unix Domain Socket${NC}"
echo -e "${WHITE}implementation with debugging output.${NC}"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Check if server is running
SERVER_RUNNING=false
if [ -S "$SOCKET_PATH" ]; then
    SERVER_RUNNING=true
fi

echo -e "${BOLD}${MAGENTA}┌─ SETUP STATUS ─────────────────────────────────────────────┐${NC}"
echo -e "${MAGENTA}│${NC}                                                             ${MAGENTA}│${NC}"
if [ "$SERVER_RUNNING" = true ]; then
    echo -e "${MAGENTA}│${NC}  UDS Server: ${GREEN}${BOLD}RUNNING ✓${NC}                                    ${MAGENTA}│${NC}"
    echo -e "${MAGENTA}│${NC}  Socket:     ${CYAN}$SOCKET_PATH${NC}"
    # Pad to 61 chars total for alignment
    padding=$((61 - ${#SOCKET_PATH}))
    printf "${MAGENTA}│${NC}%*s${MAGENTA}│${NC}\n" $padding ""
else
    echo -e "${MAGENTA}│${NC}  UDS Server: ${RED}${BOLD}NOT RUNNING ✗${NC}                                 ${MAGENTA}│${NC}"
    echo -e "${MAGENTA}│${NC}  ${YELLOW}Start the server first (see Step 1 below)${NC}               ${MAGENTA}│${NC}"
fi
echo -e "${MAGENTA}│${NC}                                                             ${MAGENTA}│${NC}"
echo -e "${BOLD}${MAGENTA}└────────────────────────────────────────────────────────────┘${NC}"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Step 1: Start Server
echo -e "${BOLD}${BLUE}STEP 1: Start the UDS Server${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${WHITE}In Terminal 1, run:${NC}"
echo
echo -e "${GREEN}  ./start_uds_server.sh${NC}"
echo
echo -e "${WHITE}This will:${NC}"
echo -e "  • Start Gunicorn on Unix socket: ${CYAN}$SOCKET_PATH${NC}"
echo -e "  • Display server connection URL"
echo -e "  • Show debugging logs for each connection"
echo
echo -e "${YELLOW}Expected output:${NC}"
echo -e "${CYAN}  ════════════════════════════════════════════════"
echo -e "  Server Running Successfully!"
echo -e "  ════════════════════════════════════════════════"
echo -e "  Socket: $SOCKET_PATH${NC}"
echo
echo -e "${YELLOW}Server debugging output will show:${NC}"
echo -e "  ${CYAN}• Timestamp of each connection${NC}"
echo -e "  ${CYAN}• HTTP method (GET, POST, etc.)${NC}"
echo -e "  ${CYAN}• Request path${NC}"
echo -e "  ${CYAN}• All HTTP headers${NC}"
echo -e "  ${CYAN}• Query string parameters${NC}"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Step 2: Test with curl
echo -e "${BOLD}${BLUE}STEP 2: Test Server with curl${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${WHITE}In Terminal 2, test the connection with curl:${NC}"
echo
echo -e "${GREEN}  # Test home page${NC}"
echo -e "  curl --unix-socket $SOCKET_PATH http://localhost/"
echo
echo -e "${GREEN}  # Test JSON API endpoint${NC}"
echo -e "  curl --unix-socket $SOCKET_PATH http://localhost/api/data"
echo
echo -e "${GREEN}  # Test with query parameters${NC}"
echo -e "  curl --unix-socket $SOCKET_PATH \"http://localhost/api/data?key=value&foo=bar\""
echo
echo -e "${GREEN}  # Pretty print JSON response${NC}"
echo -e "  curl --unix-socket $SOCKET_PATH http://localhost/api/data | jq"
echo
echo -e "${YELLOW}Expected result:${NC}"
echo -e "  ${CYAN}• HTML or JSON response from server${NC}"
echo -e "  ${CYAN}• Server terminal shows connection log${NC}"
echo -e "  ${CYAN}• No TCP/IP networking used${NC}"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Step 3: Launch Servo
echo -e "${BOLD}${BLUE}STEP 3: Launch Servo Browser${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${WHITE}Method 1: Using launcher script${NC}"
echo -e "${GREEN}  ./launch_servo.sh${NC}"
echo
echo -e "${WHITE}Method 2: Direct command${NC}"
echo -e "${GREEN}  export RUST_LOG=net=debug${NC}"
echo -e "${GREEN}  ./target/debug/servo http::unix//localhost/${NC}"
echo
echo -e "${WHITE}Method 3: Automated demo${NC}"
echo -e "${GREEN}  ./interactive_demo.sh${NC}"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# UDS URLs
echo -e "${BOLD}${BLUE}URLs TO TRY IN SERVO${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${WHITE}Type these URLs in Servo's address bar:${NC}"
echo
echo -e "${YELLOW}Hostname mapping syntax:${NC}"
echo -e "  ${CYAN}http::unix//localhost/${NC}"
echo -e "    → Maps 'localhost' to socket file"
echo
echo -e "  ${CYAN}http::unix//localhost/test${NC}"
echo -e "    → Test page"
echo
echo -e "  ${CYAN}http::unix//localhost/about${NC}"
echo -e "    → About page"
echo
echo -e "  ${CYAN}http::unix//localhost/api/data${NC}"
echo -e "    → JSON API endpoint"
echo
echo -e "${YELLOW}Explicit socket path syntax:${NC}"
echo -e "  ${CYAN}http::unix///$SOCKET_PATH/${NC}"
echo -e "    → Direct socket path (3 slashes for absolute path)"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Debugging Output
echo -e "${BOLD}${BLUE}DEBUGGING OUTPUT TO EXPECT${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${MAGENTA}${BOLD}Server Terminal (where ./start_uds_server.sh runs):${NC}"
echo -e "${CYAN}  ══════════════════════════════════════════════════════════"
echo -e "  [UDS CONNECTION] 2025-11-17 15:30:42.123"
echo -e "  ══════════════════════════════════════════════════════════"
echo -e "  Endpoint: /"
echo -e "  Method:   GET"
echo -e "  Path:     /"
echo -e ""
echo -e "  HTTP Headers:"
echo -e "    Host: localhost"
echo -e "    User-Agent: Servo/1.0"
echo -e "    Accept: text/html,application/xhtml+xml"
echo -e "    Connection: keep-alive"
echo -e "  ──────────────────────────────────────────────────────────${NC}"
echo
echo -e "${MAGENTA}${BOLD}Servo Terminal (where servo runs):${NC}"
echo -e "${CYAN}  To see debugging output, set: ${GREEN}export RUST_LOG=net=debug${NC}"
echo
echo -e "${CYAN}  You will see:${NC}"
echo -e "    ${YELLOW}• TransportUrl parsing:${NC} Parsing 'http::unix//localhost/'"
echo -e "    ${YELLOW}• Socket path resolution:${NC} localhost → $SOCKET_PATH"
echo -e "    ${YELLOW}• Connection establishment:${NC} Connecting to Unix socket"
echo -e "    ${YELLOW}• HTTP request details:${NC} GET / HTTP/1.1"
echo -e "    ${YELLOW}• Response data:${NC} Received data from socket"
echo
echo -e "${MAGENTA}${BOLD}Servo Browser Window:${NC}"
echo -e "${CYAN}  The web page will display:${NC}"
echo -e "    ${YELLOW}• Success banner${NC} - UDS connection established"
echo -e "    ${YELLOW}• HTTP Request Details table${NC}"
echo -e "      - Method: GET"
echo -e "      - Path: /"
echo -e "      - Query String: (if any)"
echo -e "      - Remote Addr: (Unix socket - no remote addr)"
echo -e "    ${YELLOW}• All HTTP Headers table${NC}"
echo -e "      - Host, User-Agent, Accept, etc."
echo -e "    ${YELLOW}• Test links${NC} to try other endpoints"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Quick Reference
echo -e "${BOLD}${BLUE}QUICK REFERENCE COMMANDS${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${WHITE}Build project:${NC}"
echo -e "  ${GREEN}./build_and_setup.sh${NC}"
echo
echo -e "${WHITE}Start server:${NC}"
echo -e "  ${GREEN}./start_uds_server.sh${NC}"
echo
echo -e "${WHITE}Test with curl:${NC}"
echo -e "  ${GREEN}curl --unix-socket $SOCKET_PATH http://localhost/${NC}"
echo
echo -e "${WHITE}Launch Servo:${NC}"
echo -e "  ${GREEN}./launch_servo.sh${NC}"
echo
echo -e "${WHITE}Run all tests:${NC}"
echo -e "  ${GREEN}./run_all_tests.sh${NC}"
echo
echo -e "${WHITE}Check for TCP connections (should be none):${NC}"
echo -e "  ${GREEN}./verify_no_tcp.sh${NC}"
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Socket Info
echo -e "${BOLD}${BLUE}UDS CONNECTION INFORMATION${NC}"
echo -e "${BLUE}───────────────────────────────────────────────────────────────${NC}"
echo
echo -e "${WHITE}Socket Directory:${NC} ${CYAN}$SOCKET_DIR${NC}"
echo -e "${WHITE}Socket Path:${NC}      ${CYAN}$SOCKET_PATH${NC}"
echo -e "${WHITE}URL Scheme:${NC}       ${CYAN}http::unix${NC}"
echo -e "${WHITE}Hostname Map:${NC}     ${CYAN}localhost → $SOCKET_PATH${NC}"
echo
if [ -S "$SOCKET_PATH" ]; then
    echo -e "${GREEN}✓ Socket file exists and is ready${NC}"
    ls -lh "$SOCKET_PATH" 2>/dev/null | awk '{print "  "$1" "$3" "$4" "$9}'
else
    echo -e "${YELLOW}⚠ Socket file not found - server not running${NC}"
fi
echo
echo -e "${YELLOW}═══════════════════════════════════════════════════════════════${NC}"
echo

# Footer
echo -e "${BOLD}${GREEN}Ready to test! 🚀${NC}"
echo
echo -e "${WHITE}For automated demo, run:${NC} ${GREEN}./interactive_demo.sh${NC}"
echo -e "${WHITE}For help, run:${NC}           ${GREEN}./build_and_setup.sh --help${NC}"
echo
