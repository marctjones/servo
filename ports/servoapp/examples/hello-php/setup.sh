#!/bin/bash
# Setup script for Hello PHP example
# Checks for PHP-FPM installation

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "Setting up Hello PHP example..."

# Check for PHP-FPM
if ! command -v php-fpm &> /dev/null; then
    echo "ERROR: php-fpm is not installed"
    echo ""
    echo "Install with:"
    echo "  Ubuntu/Debian: sudo apt install php-fpm"
    echo "  Fedora: sudo dnf install php-fpm"
    echo "  Arch: sudo pacman -S php-fpm"
    exit 1
fi

echo "PHP-FPM found: $(php-fpm --version | head -1)"

# Check for required PHP modules
echo "Checking PHP modules..."
php -m | grep -q json || echo "WARNING: json module not found"

echo ""
echo "Setup complete!"
echo "Run with: cargo run -p servoapp -- examples/hello-php/app.toml"
