#!/bin/bash
# Package ServoApp for macOS
#
# Creates a .app bundle for macOS distribution.
#
# Usage:
#   ./scripts/package-macos.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
ROOT_DIR="$(dirname "$(dirname "$PROJECT_DIR")")"

VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')
APP_NAME="ServoApp"
BUNDLE_NAME="${APP_NAME}.app"
DIST_DIR="$PROJECT_DIR/dist"

echo "Packaging ServoApp v$VERSION for macOS..."

# Build release version
echo "Building release binary..."
cd "$ROOT_DIR"
cargo build -p servoapp --release

# Create app bundle structure
echo "Creating app bundle..."
rm -rf "$DIST_DIR/$BUNDLE_NAME"
mkdir -p "$DIST_DIR/$BUNDLE_NAME/Contents/MacOS"
mkdir -p "$DIST_DIR/$BUNDLE_NAME/Contents/Resources"

# Copy binary
cp "$ROOT_DIR/target/release/servoapp" "$DIST_DIR/$BUNDLE_NAME/Contents/MacOS/"
chmod +x "$DIST_DIR/$BUNDLE_NAME/Contents/MacOS/servoapp"

# Create Info.plist
cat > "$DIST_DIR/$BUNDLE_NAME/Contents/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>servoapp</string>
    <key>CFBundleIdentifier</key>
    <string>org.servo.servoapp</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.15</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
EOF

# Create PkgInfo
echo "APPL????" > "$DIST_DIR/$BUNDLE_NAME/Contents/PkgInfo"

# Create DMG (if hdiutil is available)
if command -v hdiutil &> /dev/null; then
    echo "Creating DMG..."
    DMG_NAME="ServoApp-${VERSION}.dmg"
    rm -f "$DIST_DIR/$DMG_NAME"
    hdiutil create -volname "ServoApp" -srcfolder "$DIST_DIR/$BUNDLE_NAME" -ov -format UDZO "$DIST_DIR/$DMG_NAME"
    echo "DMG created: $DIST_DIR/$DMG_NAME"
fi

echo ""
echo "Package created successfully!"
echo "App Bundle: $DIST_DIR/$BUNDLE_NAME"
echo ""
