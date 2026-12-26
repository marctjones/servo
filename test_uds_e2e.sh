#!/bin/bash
#
# End-to-End Test for Servo Unix Domain Socket Connections
#
# This test uses the CORRECT file-path-based UDS URL syntax:
#   http::unix///path/to/socket/url_path
#
# NOT the old hostname mapping approach.
#

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

# Configuration
SOCKET_DIR="/tmp/servo-e2e-test"
SOCKET_PATH="$SOCKET_DIR/app.sock"
OUTPUT_DIR="/tmp/servo-e2e-output"

# Test tracking
TESTS_PASSED=0
TESTS_FAILED=0

echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  Servo UDS End-to-End Test${NC}"
echo -e "${CYAN}  Using file-path-based URL syntax${NC}"
echo -e "${CYAN}================================================${NC}"
echo

# Cleanup function
cleanup() {
    echo
    echo -e "${YELLOW}Cleaning up...${NC}"
    if [ -n "$GUNICORN_PID" ] && kill -0 "$GUNICORN_PID" 2>/dev/null; then
        kill "$GUNICORN_PID" 2>/dev/null || true
        wait "$GUNICORN_PID" 2>/dev/null || true
    fi
    rm -rf "$SOCKET_DIR"
    rm -rf "$OUTPUT_DIR"
    echo -e "${GREEN}Cleanup complete${NC}"
}

trap cleanup EXIT INT TERM

# Helper functions
pass() {
    echo -e "${GREEN}PASS${NC}: $1"
    ((TESTS_PASSED++))
}

fail() {
    echo -e "${RED}FAIL${NC}: $1"
    ((TESTS_FAILED++))
}

# Create directories
echo -e "${BLUE}Setting up test environment...${NC}"
mkdir -p "$SOCKET_DIR"
mkdir -p "$OUTPUT_DIR"
echo

# Start Gunicorn server
echo -e "${BLUE}Starting UDS server...${NC}"
cd examples
gunicorn \
    --bind "unix:$SOCKET_PATH" \
    --workers 1 \
    --log-level error \
    --daemon \
    --pid /tmp/servo-e2e-gunicorn.pid \
    unix_socket_server:app
cd ..

GUNICORN_PID=$(cat /tmp/servo-e2e-gunicorn.pid 2>/dev/null || echo "")

# Wait for socket
sleep 2
if [ -S "$SOCKET_PATH" ]; then
    pass "UDS server started at $SOCKET_PATH"
else
    fail "UDS server failed to start"
    exit 1
fi
echo

# Find Servo binary
SERVO_BIN=""
if [ -f "target/release/servo" ]; then
    SERVO_BIN="target/release/servo"
elif [ -f "target/debug/servo" ]; then
    SERVO_BIN="target/debug/servo"
else
    echo -e "${YELLOW}Building Servo (this may take a while)...${NC}"
    ./mach build --dev 2>&1 | tail -5
    SERVO_BIN="target/debug/servo"
fi

if [ ! -f "$SERVO_BIN" ]; then
    fail "Servo binary not found"
    exit 1
fi
pass "Found Servo binary: $SERVO_BIN"
echo

# Test 1: Basic connection using absolute socket path
echo -e "${BLUE}Test 1: Basic UDS connection (absolute path)${NC}"
TEST_URL="http::unix//$SOCKET_PATH/"
OUTPUT_FILE="$OUTPUT_DIR/test1.png"

echo -e "  URL: ${CYAN}$TEST_URL${NC}"

timeout 30 "$SERVO_BIN" \
    -z \
    -x \
    -o "$OUTPUT_FILE" \
    "$TEST_URL" 2>&1 | grep -E "(Transport|Unix|socket|http_loader)" || true

if [ -f "$OUTPUT_FILE" ]; then
    SIZE=$(stat -c%s "$OUTPUT_FILE" 2>/dev/null || stat -f%z "$OUTPUT_FILE" 2>/dev/null || echo "0")
    if [ "$SIZE" -gt 1000 ]; then
        pass "Screenshot created ($SIZE bytes)"
    else
        fail "Screenshot too small ($SIZE bytes)"
    fi
else
    fail "Screenshot not created"
fi
echo

# Test 2: API endpoint using absolute socket path
echo -e "${BLUE}Test 2: API endpoint via UDS${NC}"
TEST_URL="http::unix//$SOCKET_PATH/api/data"
OUTPUT_FILE="$OUTPUT_DIR/test2.png"

echo -e "  URL: ${CYAN}$TEST_URL${NC}"

timeout 30 "$SERVO_BIN" \
    -z \
    -x \
    -o "$OUTPUT_FILE" \
    "$TEST_URL" 2>&1 | grep -E "(Transport|Unix|socket)" || true

if [ -f "$OUTPUT_FILE" ]; then
    SIZE=$(stat -c%s "$OUTPUT_FILE" 2>/dev/null || stat -f%z "$OUTPUT_FILE" 2>/dev/null || echo "0")
    if [ "$SIZE" -gt 100 ]; then
        pass "API endpoint screenshot created ($SIZE bytes)"
    else
        fail "API screenshot too small ($SIZE bytes)"
    fi
else
    fail "API screenshot not created"
fi
echo

# Test 3: Test page using absolute socket path
echo -e "${BLUE}Test 3: Test page via UDS${NC}"
TEST_URL="http::unix//$SOCKET_PATH/test"
OUTPUT_FILE="$OUTPUT_DIR/test3.png"

echo -e "  URL: ${CYAN}$TEST_URL${NC}"

timeout 30 "$SERVO_BIN" \
    -z \
    -x \
    -o "$OUTPUT_FILE" \
    "$TEST_URL" 2>&1 | grep -E "(Transport|Unix|socket)" || true

if [ -f "$OUTPUT_FILE" ]; then
    SIZE=$(stat -c%s "$OUTPUT_FILE" 2>/dev/null || stat -f%z "$OUTPUT_FILE" 2>/dev/null || echo "0")
    if [ "$SIZE" -gt 100 ]; then
        pass "Test page screenshot created ($SIZE bytes)"
    else
        fail "Test page screenshot too small ($SIZE bytes)"
    fi
else
    fail "Test page screenshot not created"
fi
echo

# Test 4: Verify curl can still reach the socket (sanity check)
echo -e "${BLUE}Test 4: Curl sanity check${NC}"
if curl -s --unix-socket "$SOCKET_PATH" http://localhost/ | grep -q "Hello from Unix Socket"; then
    pass "Curl can reach UDS server"
else
    fail "Curl cannot reach UDS server"
fi
echo

# Summary
echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  Test Summary${NC}"
echo -e "${CYAN}================================================${NC}"
echo -e "Passed: ${GREEN}$TESTS_PASSED${NC}"
echo -e "Failed: ${RED}$TESTS_FAILED${NC}"
echo

if [ "$TESTS_FAILED" -eq 0 ]; then
    echo -e "${GREEN}ALL TESTS PASSED${NC}"
    echo
    echo "Screenshots saved to: $OUTPUT_DIR"
    exit 0
else
    echo -e "${RED}SOME TESTS FAILED${NC}"
    exit 1
fi
