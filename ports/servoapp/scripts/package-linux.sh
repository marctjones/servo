#!/bin/bash
# Package ServoApp for Linux
#
# Creates a distributable package with the binary and example apps.
#
# Usage:
#   ./scripts/package-linux.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
ROOT_DIR="$(dirname "$(dirname "$PROJECT_DIR")")"

VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')
PACKAGE_NAME="servoapp-${VERSION}-linux-x86_64"
DIST_DIR="$PROJECT_DIR/dist/$PACKAGE_NAME"

echo "Packaging ServoApp v$VERSION for Linux..."

# Build release version
echo "Building release binary..."
cd "$ROOT_DIR"
cargo build -p servoapp --release

# Create distribution directory
echo "Creating distribution package..."
rm -rf "$DIST_DIR"
mkdir -p "$DIST_DIR"
mkdir -p "$DIST_DIR/bin"
mkdir -p "$DIST_DIR/examples"

# Copy binary
cp "$ROOT_DIR/target/release/servoapp" "$DIST_DIR/bin/"
chmod +x "$DIST_DIR/bin/servoapp"

# Copy examples
cp -r "$PROJECT_DIR/examples/hello-flask" "$DIST_DIR/examples/"
cp -r "$PROJECT_DIR/examples/hello-php" "$DIST_DIR/examples/"
cp -r "$PROJECT_DIR/examples/notes-app" "$DIST_DIR/examples/"

# Create README
cat > "$DIST_DIR/README.txt" << 'EOF'
ServoApp - Language-agnostic Desktop Application Framework
==========================================================

ServoApp allows you to build desktop applications using any backend
language (Python, PHP, Go, Ruby, etc.) with Servo as the rendering engine.

Installation:
-------------
1. Add bin/ to your PATH, or copy servoapp to /usr/local/bin

Usage:
------
servoapp app.toml

Examples:
---------
# Run Flask example (requires Python + Flask + Gunicorn)
cd examples/hello-flask
../../bin/servoapp app.toml

# Run PHP example (requires PHP)
cd examples/hello-php
../../bin/servoapp app.toml

# Run Notes app (requires Python + Flask + Gunicorn)
cd examples/notes-app
../../bin/servoapp app.toml

Documentation:
--------------
https://github.com/servo/servo

License:
--------
Mozilla Public License 2.0
EOF

# Create archive
echo "Creating archive..."
cd "$PROJECT_DIR/dist"
tar -czf "${PACKAGE_NAME}.tar.gz" "$PACKAGE_NAME"

echo ""
echo "Package created successfully!"
echo "Location: $PROJECT_DIR/dist/${PACKAGE_NAME}.tar.gz"
echo ""
echo "Contents:"
tar -tzf "${PACKAGE_NAME}.tar.gz" | head -20
echo "..."
