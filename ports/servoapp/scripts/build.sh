#!/bin/bash
# Build ServoApp
#
# Usage:
#   ./scripts/build.sh          # Debug build
#   ./scripts/build.sh release  # Release build

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
ROOT_DIR="$(dirname "$(dirname "$PROJECT_DIR")")"

cd "$ROOT_DIR"

BUILD_TYPE="${1:-debug}"

echo "Building ServoApp ($BUILD_TYPE)..."

if [ "$BUILD_TYPE" = "release" ]; then
    cargo build -p servoapp --release
    BINARY_PATH="$ROOT_DIR/target/release/servoapp"
else
    cargo build -p servoapp
    BINARY_PATH="$ROOT_DIR/target/debug/servoapp"
fi

if [ -f "$BINARY_PATH" ]; then
    echo ""
    echo "Build successful!"
    echo "Binary: $BINARY_PATH"
    echo ""
    echo "Usage:"
    echo "  $BINARY_PATH app.toml"
    echo ""
else
    echo "Build failed!"
    exit 1
fi
