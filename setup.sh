#!/bin/bash

# Plugin Setup Script
# Automatically renames a nih-plug template to your new plugin name

set -e  # Exit on any error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Function to convert kebab-case to snake_case
kebab_to_snake() {
    echo "$1" | tr '-' '_'
}

# Function to convert kebab-case to PascalCase
kebab_to_pascal() {
    # Split by hyphens, capitalize each part, join
    echo "$1" | tr '-' '\n' | awk '{print toupper(substr($0,1,1)) substr($0,2)}' | tr -d '\n'
}

# Function to convert kebab-case to Title Case
kebab_to_title() {
    # Split by hyphens, capitalize each part, join with spaces
    echo "$1" | tr '-' '\n' | awk '{print toupper(substr($0,1,1)) substr($0,2)}' | tr '\n' ' ' | sed 's/ $//'
}

# Check if plugin name is provided
if [ $# -eq 0 ]; then
    print_error "Usage: $0 <plugin-name>"
    print_error "Example: $0 my-awesome-plugin"
    exit 1
fi

PLUGIN_NAME="$1"
SNAKE_CASE=$(kebab_to_snake "$PLUGIN_NAME")
PASCAL_CASE=$(kebab_to_pascal "$PLUGIN_NAME")
TITLE_CASE=$(kebab_to_title "$PLUGIN_NAME")

print_status "Setting up plugin: $PLUGIN_NAME"
print_status "Package name: $SNAKE_CASE"
print_status "Struct name: $PASCAL_CASE"
print_status "Display name: $TITLE_CASE"

# Validate plugin name (basic check)
if [[ ! "$PLUGIN_NAME" =~ ^[a-z0-9-]+$ ]]; then
    print_error "Plugin name must contain only lowercase letters, numbers, and hyphens"
    exit 1
fi

# Check if we're in a git repository
if [ ! -d ".git" ]; then
    print_warning "Not in a git repository. Initializing..."
    git init
fi

# Check if files exist
if [ ! -f "Cargo.toml" ]; then
    print_error "Cargo.toml not found. Are you in the right directory?"
    exit 1
fi

if [ ! -f "src/lib.rs" ]; then
    print_error "src/lib.rs not found. Are you in the right directory?"
    exit 1
fi

print_status "Updating Cargo.toml..."
sed -i.bak "s/name = \"nih_plug_template\"/name = \"$SNAKE_CASE\"/" Cargo.toml
rm Cargo.toml.bak

print_status "Updating bundler.toml..."
if [ -f "bundler.toml" ]; then
    sed -i.bak "s/\[nih_plug_template\]/\[$SNAKE_CASE\]/" bundler.toml
    sed -i.bak "s/name = \"Nih Plug Template\"/name = \"$TITLE_CASE\"/" bundler.toml
    rm bundler.toml.bak
fi

print_status "Updating src/lib.rs..."
# Create a temporary file for the replacements
cp src/lib.rs src/lib.rs.bak

# Replace struct names
sed -i.tmp "s/struct NihPlugTemplate/struct $PASCAL_CASE/g" src/lib.rs
sed -i.tmp "s/struct NihPlugTemplateParams/struct ${PASCAL_CASE}Params/g" src/lib.rs
sed -i.tmp "s/impl Default for NihPlugTemplate/impl Default for $PASCAL_CASE/g" src/lib.rs
sed -i.tmp "s/impl Default for NihPlugTemplateParams/impl Default for ${PASCAL_CASE}Params/g" src/lib.rs
sed -i.tmp "s/impl Plugin for NihPlugTemplate/impl Plugin for $PASCAL_CASE/g" src/lib.rs
sed -i.tmp "s/impl ClapPlugin for NihPlugTemplate/impl ClapPlugin for $PASCAL_CASE/g" src/lib.rs
sed -i.tmp "s/impl Vst3Plugin for NihPlugTemplate/impl Vst3Plugin for $PASCAL_CASE/g" src/lib.rs

# Replace parameter references
sed -i.tmp "s/Arc<NihPlugTemplateParams>/Arc<${PASCAL_CASE}Params>/g" src/lib.rs
sed -i.tmp "s/NihPlugTemplateParams::default()/${PASCAL_CASE}Params::default()/g" src/lib.rs

# Replace plugin name
sed -i.tmp "s/const NAME: &'static str = \"Nih Plug Template\"/const NAME: \&'static str = \"$TITLE_CASE\"/" src/lib.rs

# Replace CLAP ID
sed -i.tmp "s/com\.your-domain\.nih-plug-template/com.your-domain.${PLUGIN_NAME//-/-}/g" src/lib.rs

# Replace VST3 Class ID (pad to 16 characters)
VST3_ID=$(printf "%-16s" "$PLUGIN_NAME" | tr ' ' ' ')
sed -i.tmp "s/\*b\"nih-plug-templat\"/\*b\"$VST3_ID\"/" src/lib.rs

# Replace export macros
sed -i.tmp "s/nih_export_clap!(NihPlugTemplate)/nih_export_clap!($PASCAL_CASE)/" src/lib.rs
sed -i.tmp "s/nih_export_vst3!(NihPlugTemplate)/nih_export_vst3!($PASCAL_CASE)/" src/lib.rs

rm src/lib.rs.tmp

print_status "Updating README.md..."
if [ -f "README.md" ]; then
    sed -i.bak "s/# Nih Plug Template/# $TITLE_CASE/" README.md
    sed -i.bak "s/Nih Plug Template/$TITLE_CASE/g" README.md
    sed -i.bak "s/nih_plug_template/$SNAKE_CASE/g" README.md
    sed -i.bak "s/\[nih_plug_template\]/\[$SNAKE_CASE\]/" README.md
    rm README.md.bak
fi

print_status "Checking if project builds..."
if cargo check > /dev/null 2>&1; then
    print_success "Project builds successfully!"
else
    print_warning "Project may have build issues. Please check manually."
fi

print_status "Committing changes..."
git add .
git commit -m "Rename plugin to $TITLE_CASE

- Update package name to $SNAKE_CASE
- Rename structs to $PASCAL_CASE and ${PASCAL_CASE}Params
- Update plugin display name to '$TITLE_CASE'
- Update CLAP and VST3 identifiers
- Update README and documentation"

print_success "Plugin setup complete!"
print_status "Your plugin '$TITLE_CASE' is ready for development."
print_status "Build and sign for development with: cargo xtask dev-build"
print_status "Or use the wrapper script: ./dev-build.sh"
print_status "Or specify name explicitly: cargo xtask dev-build $SNAKE_CASE"
print_status "Or build separately: cargo xtask bundle $SNAKE_CASE --release"
print_status "Then sign: cargo xtask dev-sign $SNAKE_CASE"