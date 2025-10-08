#!/bin/bash

# Development Build Script
# Convenient wrapper for building and signing plugins for development

set -e  # Exit on any error

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

# Check if we're in a plugin project directory
if [ ! -f "Cargo.toml" ]; then
    echo "❌ Error: Cargo.toml not found. Are you in a plugin project directory?"
    exit 1
fi

if [ ! -f "src/lib.rs" ]; then
    echo "❌ Error: src/lib.rs not found. Are you in a plugin project directory?"
    exit 1
fi

print_status "Running development build and sign..."
print_status "This will build and sign your plugin for development use."

# Run the xtask command (it will auto-detect the plugin name)
cargo xtask dev-build

print_success "Development build complete!"
print_status "Your plugin is ready for use in your DAW."
