# rtail

Modern, high-performance log monitoring tool with advanced filtering and beautiful TUI.

[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)

## Features

- **Real-time Log Monitoring** - Watch multiple log files simultaneously with live updates
- **Advanced Filtering** - Powerful regex-based filtering with include/exclude patterns
- **Beautiful TUI** - Rich terminal interface built with Ratatui
- **High Performance** - Built in Rust for speed and reliability
- **Color Schemes** - 46+ predefined color schemes for syntax highlighting
- **Flexible Configuration** - TOML-based configuration with sensible defaults
- **Watch Mode** - Automatically detect and follow new log files
- **Syslog Support** - Parse and monitor syslog formatted logs
- **Buffer Management** - Efficient memory usage with configurable ring buffers

## Quick Start

### Installation

#### macOS (Homebrew)

```bash
brew tap jlec/rtail https://github.com/jlec/rtail
brew install rtail
```

#### Linux (Pre-built Binary)

```bash
# Download latest release
curl -L -o rtail.tar.gz "https://github.com/jlec/rtail/releases/download/v0.1.0/rtail-0.1.0-x86_64-unknown-linux-musl.tar.gz"
tar xzf rtail.tar.gz
sudo mv rtail /usr/local/bin/
```

#### Build from Source

```bash
git clone https://github.com/jlec/rtail.git
cd rtail
cargo build --release
sudo cp target/release/rtail /usr/local/bin/
```

See [INSTALL.md](INSTALL.md) for detailed installation instructions.

### Basic Usage

```bash
# Monitor a single log file
rtail /var/log/system.log

# Monitor multiple files
rtail /var/log/syslog /var/log/auth.log

# Read from stdin
tail -f /var/log/nginx/access.log | rtail -

# Use with filters
rtail --include "ERROR|WARN" /var/log/app.log
rtail --exclude "DEBUG" /var/log/app.log

# Use configuration file
rtail --config ~/.config/rtail/config.toml
```

## Configuration

rtail supports TOML configuration files for customizing behavior, colors, and filters.

### Configuration File Location

Default locations (checked in order):
1. Path specified with `--config` flag
2. `./rtail.toml` (current directory)
3. `~/.config/rtail/config.toml`
4. `/etc/rtail/config.toml`

### Example Configuration

```toml
# ~/.config/rtail/config.toml

[general]
refresh_rate = 100  # milliseconds
buffer_size = 10000  # lines

[colors]
scheme = "monokai"  # or "solarized-dark", "gruvbox", etc.

[filter]
# Include lines matching these patterns
include = [
  "ERROR",
  "WARN",
  "CRITICAL"
]

# Exclude lines matching these patterns
exclude = [
  "DEBUG",
  "INFO"
]

[files]
# Files to monitor
paths = [
  "/var/log/syslog",
  "/var/log/auth.log"
]
```

### Available Color Schemes

rtail includes 46+ predefined color schemes:

**Dark themes:** monokai, dracula, nord, gruvbox-dark, solarized-dark, tokyo-night, catppuccin-mocha, onedark, material-darker

**Light themes:** solarized-light, gruvbox-light, github-light, catppuccin-latte

**Retro themes:** amber, green-phosphor, c64, apple-ii

**Accessibility:** high-contrast, high-contrast-light, deuteranopia, protanopia, tritanopia

See [crates/rtail-config/src/colorschemes.rs](crates/rtail-config/src/colorschemes.rs) for the full list.

## Advanced Usage

### Filtering

**Include patterns** (show only matching lines):
```bash
rtail --include "ERROR" --include "WARN" app.log
rtail --include "ERROR|WARN|CRITICAL" app.log  # regex OR
```

**Exclude patterns** (hide matching lines):
```bash
rtail --exclude "DEBUG" --exclude "INFO" app.log
rtail --exclude "healthcheck" --exclude "metrics" app.log
```

**Combine include and exclude**:
```bash
# Show errors but hide known issues
rtail --include "ERROR" --exclude "IgnorableException" app.log
```

### Multiple Files

Monitor multiple files in a single view:

```bash
# All files in separate panes
rtail file1.log file2.log file3.log

# Using wildcards (shell expansion)
rtail /var/log/nginx/*.log

# Mix files and stdin
tail -f app.log | rtail - system.log
```

### Watch Mode

Automatically detect and follow new files:

```bash
# Watch directory for new log files
rtail --watch /var/log/myapp/

# Watch with file pattern
rtail --watch /var/log/nginx/ --pattern "*.log"
```

### Syslog Format

Parse syslog-formatted logs with timestamps:

```bash
rtail --format syslog /var/log/syslog
```

### Color Scheme Selection

```bash
# Use a specific color scheme
rtail --scheme monokai app.log

# List available schemes
rtail --list-schemes
```

## Architecture

rtail is built as a modular Rust workspace:

- **rtail-cli** - Command-line interface and main binary
- **rtail-core** - Core types and utilities
- **rtail-buffer** - Efficient ring buffer implementation
- **rtail-filter** - Regex-based filtering pipeline
- **rtail-config** - TOML configuration parsing and color schemes
- **rtail-tui** - Terminal user interface (Ratatui)
- **rtail-watch** - File watching and log following
- **rtail-syslog** - Syslog format parsing

Each crate is independently testable and reusable.

## Performance

rtail is designed for high performance:

- **Zero-copy** where possible
- **Efficient buffering** with ring buffers
- **Optimized regex** compilation and matching
- **Async I/O** with Tokio for non-blocking operations
- **Release builds** with LTO and size optimization

Benchmark results (on MacBook Pro M2):
- Can handle 100,000+ lines/second
- Minimal memory footprint (~5MB base)
- Sub-millisecond filtering latency

## Development

### Building

```bash
# Build all crates
cargo build

# Build release (optimized)
cargo build --release

# Build specific crate
cargo build -p rtail-cli
```

### Testing

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p rtail-filter

# Run with coverage
cargo tarpaulin --out Html
```

### Release Process

See [scripts/release.sh](scripts/release.sh) for the automated release process.

```bash
# Create a new release
./scripts/release.sh 0.2.0
```

This will:
1. Update version in all Cargo.toml files
2. Update CHANGELOG.md
3. Create and push git tag
4. Trigger GitHub Actions to build releases
5. Update Homebrew formula automatically

## Contributing

Contributions welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Write tests for your changes
4. Ensure all tests pass (`cargo test`)
5. Run formatter (`cargo fmt`)
6. Run clippy (`cargo clippy`)
7. Commit your changes (`git commit -m 'Add amazing feature'`)
8. Push to branch (`git push origin feature/amazing-feature`)
9. Open a Pull Request

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.

## Acknowledgments

Built with:
- [Ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [Tokio](https://tokio.rs) - Async runtime
- [Clap](https://github.com/clap-rs/clap) - Command-line parsing
- [Notify](https://github.com/notify-rs/notify) - File watching
- [Regex](https://github.com/rust-lang/regex) - Regular expressions

Inspired by:
- [multitail](https://www.vanheusden.com/multitail/) - Classic multi-file monitoring
- [lnav](https://lnav.org) - Log file navigator
- [stern](https://github.com/stern/stern) - Kubernetes log tailing

## Links

- **Homepage:** https://github.com/jlec/rtail
- **Documentation:** [INSTALL.md](INSTALL.md)
- **Issues:** https://github.com/jlec/rtail/issues
- **Releases:** https://github.com/jlec/rtail/releases
