#!/usr/bin/env bash
#
# Release script for rtail
#
# Usage: ./scripts/release.sh <version>
# Example: ./scripts/release.sh 0.2.0
#
# This script:
# 1. Updates version in all Cargo.toml files
# 2. Updates CHANGELOG.md with new version
# 3. Commits changes
# 4. Creates and pushes a git tag
# 5. Triggers GitHub Actions release workflow
#

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Functions
error() {
    echo -e "${RED}ERROR: $1${NC}" >&2
    exit 1
}

info() {
    echo -e "${GREEN}INFO: $1${NC}"
}

warn() {
    echo -e "${YELLOW}WARN: $1${NC}"
}

# Check if version argument provided
if [ $# -ne 1 ]; then
    error "Usage: $0 <version>\nExample: $0 0.2.0"
fi

NEW_VERSION="$1"

# Validate version format (semver)
if ! [[ "$NEW_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?$ ]]; then
    error "Invalid version format. Use semver format: X.Y.Z or X.Y.Z-prerelease"
fi

# Check if we're in the project root
if [ ! -f "Cargo.toml" ] || [ ! -d "crates" ]; then
    error "Must be run from project root directory"
fi

# Check if working directory is clean
if [ -n "$(git status --porcelain)" ]; then
    warn "Working directory is not clean. Uncommitted changes:"
    git status --short
    read -p "Continue anyway? (y/N) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 1
    fi
fi

# Get current version from workspace Cargo.toml
CURRENT_VERSION=$(grep '^version = ' Cargo.toml | head -1 | sed 's/version = "\(.*\)"/\1/')
info "Current version: $CURRENT_VERSION"
info "New version: $NEW_VERSION"

# Confirm
read -p "Proceed with release? (y/N) " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    info "Release cancelled"
    exit 0
fi

# Update workspace Cargo.toml
info "Updating workspace Cargo.toml..."
sed -i.bak "s/^version = \".*\"/version = \"$NEW_VERSION\"/" Cargo.toml
rm -f Cargo.toml.bak

# Update Cargo.lock
info "Updating Cargo.lock..."
cargo check --quiet

# Update CHANGELOG.md
if [ ! -f "CHANGELOG.md" ]; then
    warn "CHANGELOG.md not found, creating one..."
    cat > CHANGELOG.md <<EOF
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [${NEW_VERSION}] - $(date +%Y-%m-%d)

### Added
- Initial release

EOF
else
    info "Updating CHANGELOG.md..."
    # Insert new version section after the header
    CHANGELOG_ENTRY="## [${NEW_VERSION}] - $(date +%Y-%m-%d)\n\n### Added\n- \n\n### Changed\n- \n\n### Fixed\n- \n"

    # Use perl for in-place editing (works on both Linux and macOS)
    perl -i -pe "BEGIN{undef $/;} s/# Changelog\n\n/# Changelog\n\n${CHANGELOG_ENTRY}\n/" CHANGELOG.md

    warn "Please edit CHANGELOG.md to add release notes"
    read -p "Press enter when done editing CHANGELOG.md..."
fi

# Commit changes
info "Committing version bump..."
git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -m "chore: bump version to ${NEW_VERSION}"

# Create tag
TAG_NAME="v${NEW_VERSION}"
info "Creating tag ${TAG_NAME}..."
git tag -a "$TAG_NAME" -m "Release ${NEW_VERSION}"

# Push
info "Pushing commit and tag..."
git push origin main
git push origin "$TAG_NAME"

info "Release initiated!"
info "GitHub Actions will now build and publish the release."
info "Monitor progress at: https://github.com/jlec/rtail/actions"
info ""
info "After the release is published, users can install with:"
info "  brew tap jlec/rtail https://github.com/jlec/rtail"
info "  brew install rtail"
