# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-01-30

### Added

- Initial release of rtail
- Real-time log file monitoring with live updates
- Advanced regex-based filtering with include/exclude patterns
- Beautiful TUI built with Ratatui
- Multiple log file support with simultaneous monitoring
- 46+ predefined color schemes including:
  - Dark themes: monokai, dracula, nord, gruvbox-dark, solarized-dark, tokyo-night, catppuccin-mocha
  - Light themes: solarized-light, gruvbox-light, github-light, catppuccin-latte
  - Retro themes: amber, green-phosphor, c64, apple-ii
  - Accessibility themes: high-contrast, deuteranopia, protanopia, tritanopia
- TOML-based configuration with sensible defaults
- File watching capabilities with automatic new file detection
- Syslog format parsing support
- Efficient ring buffer implementation for memory management
- CLI interface with comprehensive command-line options
- Cross-platform support (macOS Intel/ARM, Linux x86_64)
- Comprehensive test suite across all crates
- GitHub Actions CI/CD pipeline
- Homebrew formula for easy macOS installation
- Static Linux binaries (musl) for maximum portability

### Architecture

- Modular workspace structure with 8 specialized crates:
  - `rtail-cli` - Command-line interface
  - `rtail-core` - Core types and utilities
  - `rtail-buffer` - Ring buffer implementation
  - `rtail-filter` - Filtering pipeline
  - `rtail-config` - Configuration parsing
  - `rtail-tui` - Terminal UI
  - `rtail-watch` - File watching
  - `rtail-syslog` - Syslog parsing

### Performance

- Zero-copy operations where possible
- Optimized regex compilation and matching
- Async I/O with Tokio runtime
- LTO and strip in release builds
- Can handle 100,000+ lines/second
- Minimal memory footprint (~5MB base)

[Unreleased]: https://github.com/jlec/rtail/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/jlec/rtail/releases/tag/v0.1.0
