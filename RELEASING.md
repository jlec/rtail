# Release Process

Complete guide for maintainers on how to release new versions of rtail.

## Overview

The release process is automated via GitHub Actions. The `scripts/release.sh` script handles version bumping and creates the necessary git tag to trigger the automated build and release workflow.

## Prerequisites

Before releasing:

1. **Clean working directory**
   ```bash
   git status  # Should be clean
   ```

2. **Up-to-date main branch**
   ```bash
   git checkout main
   git pull origin main
   ```

3. **All tests passing**
   ```bash
   cargo test --all
   cargo clippy --all
   cargo fmt --check
   ```

4. **CHANGELOG.md updated**
   - Review unreleased changes
   - Ensure all notable changes are documented

## Release Steps

### 1. Version Selection

Follow [Semantic Versioning](https://semver.org):

- **MAJOR** (X.0.0): Breaking API changes
- **MINOR** (0.X.0): New features, backwards compatible
- **PATCH** (0.0.X): Bug fixes, backwards compatible

### 2. Run Release Script

```bash
./scripts/release.sh <version>
```

**Example:**
```bash
./scripts/release.sh 0.2.0
```

This script will:

1. **Validate version format** - Ensures semantic versioning
2. **Update workspace Cargo.toml** - Bumps version field
3. **Update Cargo.lock** - Regenerates lock file
4. **Update CHANGELOG.md** - Inserts new version section
5. **Prompt for manual editing** - Allows you to fill in release notes
6. **Commit changes** - Creates version bump commit
7. **Create git tag** - Tags as `vX.Y.Z`
8. **Push to remote** - Pushes commit and tag to GitHub

### 3. Monitor GitHub Actions

Once the tag is pushed, GitHub Actions will:

1. **Create GitHub Release** - Draft release with tag
2. **Build binaries** for all platforms:
   - macOS x86_64 (Intel)
   - macOS aarch64 (Apple Silicon)
   - Linux x86_64-musl (static binary)
3. **Generate SHA256 checksums** for verification
4. **Upload artifacts** to GitHub release

Monitor at: https://github.com/jlec/rtail/actions

**Note:** Homebrew formula must be updated separately (see Step 4)

### 4. Update Homebrew Formula

After GitHub Actions completes and binaries are published, update the Homebrew tap:

```bash
cd ../homebrew-rtail

# Get the new version and checksums
VERSION="0.2.0"  # Your new version
curl -L "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-apple-darwin.tar.gz.sha256"
curl -L "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-aarch64-apple-darwin.tar.gz.sha256"
curl -L "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz.sha256"

# Update Formula/rtail.rb with new version and checksums
# Edit the file manually or use sed

# Commit and push
git add Formula/rtail.rb
git commit -m "chore: update formula to v${VERSION}"
git push origin main
```

### 5. Verify Release

Once Homebrew formula is updated:

1. **Check release page** - https://github.com/jlec/rtail/releases
   - Verify all artifacts uploaded
   - Verify checksums present
   - Check release notes

2. **Test installation**:

   **macOS:**
   ```bash
   brew update
   brew upgrade rtail  # If already installed
   # Or fresh install
   brew uninstall rtail  # Clean slate
   brew install rtail
   rtail --version
   ```

   **Linux:**
   ```bash
   # Download and verify
   VERSION="0.2.0"  # Your version
   curl -L -o rtail.tar.gz "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz"
   curl -L -o rtail.tar.gz.sha256 "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz.sha256"
   shasum -a 256 -c rtail.tar.gz.sha256
   tar xzf rtail.tar.gz
   ./rtail --version
   ```

3. **Smoke test**:
   ```bash
   echo "test log entry" > test.log
   rtail test.log  # Should display log
   rtail --help    # Should show help
   ```

### 6. Publish Release Notes

Edit the GitHub release to add:
- High-level summary
- Key features or fixes
- Breaking changes (if any)
- Upgrade instructions (if needed)
- Link to CHANGELOG

## Manual Release (If Automation Fails)

If GitHub Actions fails, you can create a manual release:

### Build Binaries Locally

**macOS Intel:**
```bash
cargo build --release --target x86_64-apple-darwin
strip target/x86_64-apple-darwin/release/rtail
tar czf rtail-${VERSION}-x86_64-apple-darwin.tar.gz -C target/x86_64-apple-darwin/release rtail
shasum -a 256 rtail-${VERSION}-x86_64-apple-darwin.tar.gz > rtail-${VERSION}-x86_64-apple-darwin.tar.gz.sha256
```

**macOS Apple Silicon:**
```bash
cargo build --release --target aarch64-apple-darwin
strip target/aarch64-apple-darwin/release/rtail
tar czf rtail-${VERSION}-aarch64-apple-darwin.tar.gz -C target/aarch64-apple-darwin/release rtail
shasum -a 256 rtail-${VERSION}-aarch64-apple-darwin.tar.gz > rtail-${VERSION}-aarch64-apple-darwin.tar.gz.sha256
```

**Linux (requires Docker or Linux machine):**
```bash
# Using cross for cross-compilation
cargo install cross
cross build --release --target x86_64-unknown-linux-musl
strip target/x86_64-unknown-linux-musl/release/rtail
tar czf rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz -C target/x86_64-unknown-linux-musl/release rtail
shasum -a 256 rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz > rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz.sha256
```

### Upload to GitHub Release

1. Go to https://github.com/jlec/rtail/releases/new
2. Select the tag created by release script
3. Upload all `.tar.gz` and `.sha256` files
4. Write release notes
5. Publish release

### Update Homebrew Formula in Tap Repository

```bash
# Navigate to homebrew-rtail repository
cd ../homebrew-rtail

# Get checksums from GitHub release
VERSION="0.2.0"
curl -L "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-apple-darwin.tar.gz" -o intel.tar.gz
curl -L "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-aarch64-apple-darwin.tar.gz" -o arm.tar.gz
curl -L "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz" -o linux.tar.gz

INTEL_SHA=$(shasum -a 256 intel.tar.gz | awk '{print $1}')
ARM_SHA=$(shasum -a 256 arm.tar.gz | awk '{print $1}')
LINUX_SHA=$(shasum -a 256 linux.tar.gz | awk '{print $1}')

# Update Formula/rtail.rb with version and checksums
sed -i '' "s/version \".*\"/version \"${VERSION}\"/" Formula/rtail.rb
sed -i '' "s|download/v.*/rtail-.*-x86_64-apple-darwin.tar.gz|download/v${VERSION}/rtail-${VERSION}-x86_64-apple-darwin.tar.gz|" Formula/rtail.rb
sed -i '' "s/sha256 \".*\" # x86_64/sha256 \"${INTEL_SHA}\" # x86_64/" Formula/rtail.rb
sed -i '' "s|download/v.*/rtail-.*-aarch64-apple-darwin.tar.gz|download/v${VERSION}/rtail-${VERSION}-aarch64-apple-darwin.tar.gz|" Formula/rtail.rb
sed -i '' "s/sha256 \".*\" # aarch64/sha256 \"${ARM_SHA}\" # aarch64/" Formula/rtail.rb
sed -i '' "s|download/v.*/rtail-.*-x86_64-unknown-linux-musl.tar.gz|download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz|" Formula/rtail.rb
sed -i '' "/on_linux/,/end/ s/sha256 \".*\"/sha256 \"${LINUX_SHA}\"/" Formula/rtail.rb

# Commit and push
git add Formula/rtail.rb
git commit -m "chore: update Homebrew formula to v${VERSION}"
git push origin main
```

## Post-Release

### Announce Release

Consider announcing on:
- Project README (update badges if needed)
- Social media
- Reddit (r/rust, relevant subreddits)
- Community forums
- Your blog/website

### Monitor Issues

After release:
- Watch for installation issues
- Monitor GitHub issues
- Respond to user feedback
- Prepare hotfix if critical bugs found

### Prepare for Next Release

1. **Create "Unreleased" section in CHANGELOG.md**:
   ```markdown
   ## [Unreleased]

   ### Added

   ### Changed

   ### Fixed
   ```

2. **Update version in development**:
   - Optionally bump to next `-dev` version
   - Or leave at current version until next release

## Hotfix Process

For critical bugs requiring immediate fix:

1. **Create hotfix branch**:
   ```bash
   git checkout -b hotfix/v0.1.1 v0.1.0
   ```

2. **Apply fix and test**:
   ```bash
   # Make changes
   git add .
   git commit -m "fix: critical bug description"
   ```

3. **Release hotfix**:
   ```bash
   ./scripts/release.sh 0.1.1
   ```

4. **Merge back to main**:
   ```bash
   git checkout main
   git merge hotfix/v0.1.1
   git push origin main
   ```

## Troubleshooting

### Release script fails

**Issue:** Script exits with version validation error

**Solution:** Ensure version follows semver format: `X.Y.Z` or `X.Y.Z-prerelease`

---

**Issue:** Working directory not clean

**Solution:** Commit or stash changes before running release script

---

**Issue:** Cannot push tag

**Solution:** Check git remote permissions and ensure tag doesn't already exist

### GitHub Actions fails

**Issue:** Build fails for specific platform

**Solution:**
1. Check Actions logs for specific error
2. Test build locally for that target
3. Fix issue and push fix to main
4. Delete failed tag: `git push --delete origin vX.Y.Z`
5. Re-run release script

---

**Issue:** Checksum generation fails

**Solution:** Ensure `shasum` available in runner environment

### Homebrew installation fails

**Issue:** Formula cannot download release

**Solution:** Verify GitHub release is published (not draft)

---

**Issue:** Checksum mismatch

**Solution:**
1. Verify checksums in GitHub release match Formula
2. Re-download release assets
3. Update Formula with correct checksums

## Version History

Keep track of major releases:

- **v0.1.0** (2026-01-30) - Initial release
- **vX.Y.Z** (YYYY-MM-DD) - Future releases...

## References

- [Semantic Versioning](https://semver.org)
- [Keep a Changelog](https://keepachangelog.com)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Homebrew Formula Cookbook](https://docs.brew.sh/Formula-Cookbook)
