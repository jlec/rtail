# Installation Guide

Complete installation instructions for rtail across different platforms.

## Quick Install

### macOS (Homebrew)

```bash
# Add the rtail tap
brew tap jlec/rtail https://github.com/jlec/rtail

# Install rtail
brew install rtail

# Verify installation
rtail --version
```

### Linux

#### Pre-built Binary (x86_64)

```bash
# Download latest release (replace VERSION with actual version)
VERSION="0.1.0"
curl -L -o rtail.tar.gz "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz"

# Verify checksum
curl -L -o rtail.tar.gz.sha256 "https://github.com/jlec/rtail/releases/download/v${VERSION}/rtail-${VERSION}-x86_64-unknown-linux-musl.tar.gz.sha256"
shasum -a 256 -c rtail.tar.gz.sha256

# Extract and install
tar xzf rtail.tar.gz
sudo mv rtail /usr/local/bin/
sudo chmod +x /usr/local/bin/rtail

# Verify installation
rtail --version
```

## Build from Source

### Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))
- Git

### Build Steps

```bash
# Clone repository
git clone https://github.com/jlec/rtail.git
cd rtail

# Build release binary
cargo build --release

# Install to system
sudo cp target/release/rtail /usr/local/bin/

# Or install for current user only
mkdir -p ~/.local/bin
cp target/release/rtail ~/.local/bin/

# Verify installation
rtail --version
```

### Cross-Compilation

#### Building for Different Targets

```bash
# Install target
rustup target add <target-triple>

# Build for target
cargo build --release --target <target-triple>
```

**Common targets:**
- `x86_64-apple-darwin` - macOS Intel
- `aarch64-apple-darwin` - macOS Apple Silicon
- `x86_64-unknown-linux-musl` - Linux x86_64 (static)
- `x86_64-unknown-linux-gnu` - Linux x86_64 (dynamic)
- `aarch64-unknown-linux-musl` - Linux ARM64 (static)

#### Linux Cross-Compilation from macOS

```bash
# Install cross-compilation tool
cargo install cross

# Build for Linux
cross build --release --target x86_64-unknown-linux-musl
```

## Platform-Specific Notes

### macOS

**Apple Silicon (M1/M2/M3) Support:**
- Native ARM64 binary available
- Use Homebrew for automatic architecture detection
- Rosetta 2 translation not required

**Intel Mac Support:**
- Native x86_64 binary available
- Full performance on Intel processors

**Permissions:**
- May need to allow binary in System Preferences > Security & Privacy
- Or run: `xattr -d com.apple.quarantine /usr/local/bin/rtail`

### Linux

**Static Binaries (musl):**
- Pre-built binaries use musl libc for maximum portability
- Work on any Linux distribution without runtime dependencies
- Slightly larger binary size but completely self-contained

**Dynamic Binaries (glibc):**
- Build from source for glibc-based systems
- Smaller binary but requires compatible glibc version

**Required Permissions:**
- Reading system logs may require root or membership in `adm` group:
  ```bash
  sudo usermod -a -G adm $USER
  ```

## Verification

After installation, verify rtail works correctly:

```bash
# Check version
rtail --version

# Test with a log file
echo "test log entry" > test.log
rtail test.log

# Test with stdin
echo "another test" | rtail -

# Check help
rtail --help
```

## Troubleshooting

### Command not found

**Issue:** `rtail: command not found`

**Solution:**
- Ensure installation directory is in your `PATH`
- For Homebrew: `/opt/homebrew/bin` (Apple Silicon) or `/usr/local/bin` (Intel)
- For manual install: Add `~/.local/bin` to PATH:
  ```bash
  echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
  source ~/.bashrc
  ```

### Permission denied (macOS)

**Issue:** `"rtail" cannot be opened because the developer cannot be verified`

**Solution:**
```bash
xattr -d com.apple.quarantine $(which rtail)
```

Or: System Preferences > Security & Privacy > Allow anyway

### Binary incompatible with system

**Issue:** `cannot execute binary file: Exec format error`

**Solution:**
- Verify you downloaded the correct architecture:
  ```bash
  uname -m  # Shows your CPU architecture
  ```
- Download matching binary:
  - `x86_64` for Intel/AMD 64-bit
  - `aarch64`/`arm64` for ARM 64-bit (Apple Silicon, ARM servers)

### Missing system libraries (Linux)

**Issue:** `error while loading shared libraries`

**Solution:**
- Use the musl static binary (no dependencies)
- Or install required libraries:
  ```bash
  # Ubuntu/Debian
  sudo apt-get update && sudo apt-get install -y libc6

  # Fedora/RHEL
  sudo dnf install glibc
  ```

## Uninstallation

### Homebrew

```bash
brew uninstall rtail
brew untap jlec/rtail
```

### Manual Installation

```bash
# Remove binary
sudo rm /usr/local/bin/rtail
# or
rm ~/.local/bin/rtail

# Remove config files (optional)
rm -rf ~/.config/rtail
```

## Updating

### Homebrew

```bash
brew update
brew upgrade rtail
```

### Manual Installation

```bash
# Download and install new version (same as installation steps)
# Or rebuild from source with latest code
git pull
cargo build --release
sudo cp target/release/rtail /usr/local/bin/
```

## Alternative Installation Methods

### Cargo (Rust Package Manager)

*Coming soon - once published to crates.io*

```bash
cargo install rtail-cli
```

### Nix/NixOS

*Coming soon - once added to nixpkgs*

```bash
nix-env -iA nixpkgs.rtail
```

### Arch Linux (AUR)

*Coming soon - community package*

```bash
yay -S rtail
```

## Getting Help

- **Documentation:** [README.md](README.md)
- **Issues:** [GitHub Issues](https://github.com/jlec/rtail/issues)
- **Source Code:** [GitHub Repository](https://github.com/jlec/rtail)

## Next Steps

After installation, see the [README.md](README.md) for:
- Usage examples
- Configuration options
- Advanced features
- Tips and tricks
