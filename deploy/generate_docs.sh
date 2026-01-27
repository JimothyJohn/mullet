#!/bin/bash
set -e

# Define colors for output
GREEN='\033[0;32m'
NC='\033[0m' # No Color

echo -e "${GREEN}Generating workspace documentation...${NC}"

# Ensure we are in the workspace root or can find Cargo.toml
if [ ! -f "Cargo.toml" ]; then
    echo "Error: Cargo.toml not found. Please run this script from the workspace root."
    exit 1
fi

# Clean old docs (optional, ensures fresh build)
# cargo clean --doc

# Generate docs
# --workspace: Document all members
# --no-deps: Focus on our code (remove if you want dependencies documented)
# --document-private-items: Good for internal development
cargo doc --workspace --no-deps --document-private-items

echo -e "${GREEN}Moving documentation to docs/...${NC}"
rm -rf docs
mkdir -p docs
cp -r target/doc/* docs/

# Create a redirect to the main crate (mullet) if no index.html exists
if [ ! -f "docs/index.html" ]; then
    echo '<meta http-equiv="refresh" content="0; url=mullet/index.html">' > docs/index.html
fi

echo -e "${GREEN}Documentation generated at docs/index.html${NC}"
if [[ "$OSTYPE" == "darwin"* ]]; then
    open docs/index.html
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    xdg-open docs/index.html
fi
