#!/bin/bash
#
# ServoApp Test Runner
#
# Runs all unit tests, integration tests, and reports coverage.

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${BLUE}=====================================${NC}"
echo -e "${BLUE}ServoApp Test Suite${NC}"
echo -e "${BLUE}=====================================${NC}"
echo

# Navigate to servoapp directory
cd "$(dirname "$0")"

# Run unit tests
echo -e "${BLUE}Running unit tests...${NC}"
cargo test --lib 2>&1
echo -e "${GREEN}✓ Unit tests passed${NC}"
echo

# Run integration tests
echo -e "${BLUE}Running integration tests...${NC}"
cargo test --test integration_tests 2>&1
echo -e "${GREEN}✓ Integration tests passed${NC}"
echo

# Run all tests with verbose output
echo -e "${BLUE}Running all tests with summary...${NC}"
cargo test 2>&1

echo
echo -e "${GREEN}=====================================${NC}"
echo -e "${GREEN}All tests passed!${NC}"
echo -e "${GREEN}=====================================${NC}"

# Count tests
UNIT_TESTS=$(cargo test --lib 2>&1 | grep "test result:" | grep -oP '\d+(?= passed)')
INTEGRATION_TESTS=$(cargo test --test integration_tests 2>&1 | grep "test result:" | grep -oP '\d+(?= passed)')
TOTAL=$((UNIT_TESTS + INTEGRATION_TESTS))

echo
echo -e "Test Summary:"
echo -e "  Unit tests:        ${YELLOW}${UNIT_TESTS}${NC}"
echo -e "  Integration tests: ${YELLOW}${INTEGRATION_TESTS}${NC}"
echo -e "  Total:             ${GREEN}${TOTAL}${NC}"
echo

# Note about coverage
echo -e "${BLUE}Note:${NC} For code coverage, install cargo-tarpaulin:"
echo -e "  cargo install cargo-tarpaulin"
echo -e "  cargo tarpaulin -p servoapp --out Html"
