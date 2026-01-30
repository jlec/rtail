# rtail-tui

Terminal UI components for rtail using ratatui.

## Status: Phase 3 Day 26-28 Complete

Basic window rendering implementation with tests.

## Features Implemented

- ✅ **App Structure**: Main application state with windows, config, focus management
- ✅ **Window Management**: Individual windows with buffers, labels, scroll state
- ✅ **Layout Calculation**: Equal-height window distribution with status lines
- ✅ **Rendering**: Status lines and window data with focus indicators
- ✅ **Basic Input**: Quit (q/Q/Ctrl+C) and focus navigation (Up/Down arrows)

## Tests

**24 tests passing:**
- 12 unit tests (modules)
- 3 app tests
- 5 layout tests
- 4 render tests

## Example

Run the basic TUI example:

```bash
cargo run --example basic_tui
```

This shows a single window with sample log data. Press:
- `q` or `Q` to quit
- `Up`/`Down` arrows to change focus (when multiple windows exist)

## Architecture

```
App
 ├── windows: Vec<Window>  - All managed windows
 ├── config: Config         - Application configuration
 ├── focus: usize          - Currently focused window index
 └── should_quit: bool     - Exit flag

Window
 ├── source_id: SourceId   - Unique source identifier
 ├── label: String         - Display name
 ├── buffer: SharedBuffer  - Log line storage
 ├── scroll_offset: usize  - Scrollback position
 ├── auto_scroll: bool     - Follow tail mode
 └── visible: bool         - Show/hide flag
```

## Rendering Pipeline

1. **Layout Calculation** (`layout.rs`):
   - Divide terminal height equally among windows
   - Reserve space for status lines and split lines
   - Return `WindowPosition` for each window

2. **Status Line** (`render.rs`):
   - Show filename/label, line count, byte count
   - Highlight focused window (cyan background)
   - Gray background for unfocused windows

3. **Data Window** (`render.rs`):
   - Display visible lines from buffer
   - Cyan border for focused, gray for unfocused
   - Show last N lines that fit in window height

## Next Steps (Phase 3 continuation)

**Day 29-30: Input Handling**
- Full keyboard binding implementation
- Pause/resume functionality
- Window navigation and selection

**Day 31-33: Scrollback Mode**
- Enter/exit scrollback
- Navigate history with arrows/page keys
- Search within scrollback
- Save buffer to file

**Day 34-35: Window Management**
- Add window (prompt for file path)
- Delete window (with confirmation)
- Swap windows
- Hide/show windows

**Day 36-40: Full Integration**
- Event loop with file watching
- Real-time updates from FileWatcher
- 60 FPS rendering with dirty tracking
- Integration with rtail-cli

## Dependencies

- `ratatui` 0.30 - Terminal UI framework
- `crossterm` - Cross-platform terminal control
- `tokio` - Async runtime
- `rtail-core` - Core types (LogLine, SourceId)
- `rtail-buffer` - Circular buffer
- `rtail-filter` - Filtering and color schemes
- `rtail-config` - Configuration parsing
