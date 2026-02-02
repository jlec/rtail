# RTAIL Quick Start Guide

## For Users - Installing rtail

### macOS (Homebrew) - EASIEST

```bash
# Add the tap
brew tap jlec/rtail

# Install rtail
brew install rtail

# Verify installation
rtail --version
```

### Linux

```bash
# Download the latest release
curl -L -o rtail.tar.gz "https://github.com/jlec/rtail/releases/latest/download/rtail-x86_64-unknown-linux-musl.tar.gz"

# Extract
tar xzf rtail.tar.gz

# Install (requires sudo)
sudo mv rtail /usr/local/bin/

# Verify
rtail --version
```

### From Source

```bash
# Clone the repository
git clone https://github.com/jlec/rtail.git
cd rtail

# Build with Cargo
cargo build --release

# Binary will be at: target/release/rtail
./target/release/rtail --version
```

---

## For Maintainers - Creating a Release

### Prerequisites

1. Ensure all tests pass: `cargo test --workspace`
2. Update CHANGELOG.md with release notes
3. Commit all changes to main branch

### Release Process (3 steps)

#### 1. Run the release script

```bash
./scripts/release.sh 0.1.0
```

This will:
- Update version in all Cargo.toml files
- Update Cargo.lock
- Create a git tag (v0.1.0)
- Open CHANGELOG.md for editing
- Push tag to trigger GitHub Actions

#### 2. Monitor GitHub Actions

Visit: https://github.com/jlec/rtail/actions

The workflow will:
- Build binaries for macOS (Intel + Apple Silicon) and Linux
- Create GitHub release with artifacts
- Generate SHA256 checksums
- Update Homebrew formula automatically

#### 3. Announce the release

Once GitHub Actions completes:
- Release page: https://github.com/jlec/rtail/releases
- Share on social media, forums, etc.

---

## What Happens During a Release

### Automated by GitHub Actions

1. **Build Matrix** - Compiles for 3 targets:
   - `x86_64-apple-darwin` (Intel Mac)
   - `aarch64-apple-darwin` (Apple Silicon Mac)
   - `x86_64-unknown-linux-musl` (Linux)

2. **Create Artifacts**:
   - Compressed tarballs (`.tar.gz`)
   - SHA256 checksums (`.sha256`)

3. **GitHub Release**:
   - Creates release with version tag
   - Uploads all artifacts
   - Includes release notes from CHANGELOG

4. **Homebrew Formula**:
   - Formula maintained in separate repository: https://github.com/jlec/homebrew-rtail
   - Must be updated manually after release (see RELEASING.md)

### Manual Steps Required

- None! Just run `./scripts/release.sh <version>`

---

## Version Numbering

Follow [Semantic Versioning](https://semver.org/):

- `0.1.0` - Initial release
- `0.2.0` - New features (backward compatible)
- `0.2.1` - Bug fixes
- `1.0.0` - Stable API, production ready

---

## Testing Before Release

### 1. Build locally

```bash
cargo build --release
```

### 2. Test the binary

```bash
./target/release/rtail /var/log/system.log
```

### 3. Run all tests

```bash
cargo test --workspace
```

### 4. Check for warnings

```bash
cargo clippy --workspace
```

---

## Troubleshooting

### Release script fails

**Problem**: Script exits with error

**Solution**: Check that:
- Working directory is clean: `git status`
- On main branch: `git branch --show-current`
- Valid semantic version: `0.1.0`, not `v0.1.0`

### GitHub Actions fails

**Problem**: Build fails in CI

**Solution**:
- Check Actions tab for error logs
- Common issues:
  - Missing rust targets: Add in workflow
  - Test failures: Fix locally first
  - Permissions: Check GitHub token

### Homebrew install fails

**Problem**: `brew install rtail` doesn't work

**Solution**:
- Ensure tap is added: `brew tap jlec/rtail`
- Check formula: `brew info rtail`
- Try reinstall: `brew reinstall rtail`

---

## File Structure

```
rtail/
├── .github/
│   └── workflows/
│       └── release.yml          # CI/CD for releases
├── scripts/
│   └── release.sh               # Release automation
├── CHANGELOG.md                 # Version history
├── RELEASING.md                 # Detailed release guide
├── INSTALL.md                   # Installation details
└── README.md                    # Project overview

homebrew-rtail/                  # Separate tap repository
└── Formula/
    └── rtail.rb                 # Homebrew formula
```

---

## Quick Commands Reference

```bash
# Create a release
./scripts/release.sh 0.1.0

# Build locally
cargo build --release

# Run tests
cargo test --workspace

# Install from Homebrew (after release)
brew tap jlec/rtail
brew install rtail

# Update Homebrew formula (in separate homebrew-rtail repo)
# See RELEASING.md for instructions

# Check binary size
ls -lh target/release/rtail
```

---

## Next Steps

1. **First Release**: Run `./scripts/release.sh 0.1.0`
2. **Push Changes**: `git push origin main`
3. **Monitor**: Watch GitHub Actions build
4. **Test Install**: `brew install rtail` (after release)
5. **Celebrate**: 🎉

---

## Support

- Issues: https://github.com/jlec/rtail/issues
- Discussions: https://github.com/jlec/rtail/discussions
- Documentation: See README.md and INSTALL.md

---

**Ready to ship!** 🚀
