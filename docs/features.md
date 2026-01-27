# RTAIL Feature Matrix

## Purpose

This document provides a comprehensive, structured inventory of all features organized by functional category. Each feature is classified by priority (CORE/IMPORTANT/OPTIONAL) based on the feature triage analysis.

## Legend

- ✅ **CORE**: Essential features that define RTAIL's value proposition
- ⚠️ **IMPORTANT**: Valuable features that enhance usability for many users
- 💡 **OPTIONAL**: Nice-to-have features if time permits
- ⛔ **EXCLUDED**: Features intentionally excluded (see feature-triage.md)

---

## 1. File Operations

### ✅ Basic File Monitoring

**Description**: Monitor log files for new content in real-time.

**Features**:
- Tail one or more files simultaneously
- Display last N lines on startup (configurable)
- Automatically scroll as new lines arrive
- Handle binary files gracefully (display as hex or skip)
- Handle non-UTF8 files (attempt decode, fall back to binary mode)

**CLI Examples**:
```bash
# Monitor single file
rtail /var/log/syslog

# Monitor multiple files
rtail /var/log/syslog /var/log/auth.log /var/log/apache2/error.log

# Show last 100 lines on start
rtail -n 100 /var/log/app.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/syslog"
initial_lines = 10
```

---

### ✅ Log Rotation Handling

**Description**: Handle log rotation gracefully without losing data.

**Features**:
- Follow filename (not file descriptor)
- Detect file rotation (inode change, size decrease)
- Automatically reopen new file
- Show rotation event in status line
- Handle deletion/recreation

**CLI Examples**:
```bash
# Follow by filename (handles rotation)
rtail --follow /var/log/app.log

# Apply to all files
rtail --follow-all /var/log/*.log
```

**Configuration Example**:
```toml
[global]
follow_all = true

[[source]]
type = "file"
path = "/var/log/app.log"
follow = true
```

---

### ✅ Retry on Missing Files

**Description**: Wait for files that don't exist yet and automatically open them when created.

**Features**:
- Retry opening files that fail with ENOENT
- Configurable retry interval
- Show "waiting for file" status
- Timeout after max retries (configurable)

**CLI Examples**:
```bash
# Wait for file to be created
rtail --retry /var/log/newapp.log

# Custom retry interval (default: 1 second)
rtail --retry --retry-interval 5 /var/log/newapp.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/newapp.log"
retry = true
retry_interval = "5s"
max_retries = 60  # Give up after 5 minutes
```

---

### ⚠️ Wildcard File Monitoring

**Description**: Automatically follow the newest file matching a pattern.

**Features**:
- Monitor wildcard pattern (e.g., `app-*.log`)
- Automatically switch to newest matching file
- Check for new files periodically (configurable interval)
- Show current file in status line
- Support glob patterns (**/*.log)

**CLI Examples**:
```bash
# Follow newest matching file, check every 10 seconds
rtail --wildcard --interval 10 "/var/log/app-*.log"

# Recursive glob
rtail --wildcard "/var/log/**/*.log"
```

**Configuration Example**:
```toml
[[source]]
type = "wildcard"
pattern = "/var/log/app-*.log"
check_interval = "10s"
```

---

### ⚠️ Directory Watching

**Description**: Monitor directory for new files and automatically tail them.

**Features**:
- Watch directory for file creation
- Automatically create window for new files
- Apply filters to select files (regex on filename)
- Merge all files or separate windows
- Limit number of files (newest N)

**CLI Examples**:
```bash
# Watch directory, create window for each new file
rtail --watch-dir --interval 5 /var/log/services/

# Watch directory, merge all files
rtail --watch-dir --merge /var/log/services/

# Filter by pattern
rtail --watch-dir --filter "\.log$" /var/log/services/
```

**Configuration Example**:
```toml
[[source]]
type = "directory"
path = "/var/log/services/"
check_interval = "5s"
file_pattern = "\\.log$"
merge = true
max_files = 10
```

---

### ⛔ Remote File Monitoring (Excluded)

**Rationale**: Better handled by `ssh user@host rtail file.log` or log aggregation systems.

**Alternative**: Users can SSH directly: `ssh server "rtail /var/log/app.log"`

---

## 2. Command Execution

### ✅ Execute Commands

**Description**: Run commands and monitor their output in real-time.

**Features**:
- Execute command and display stdout/stderr
- Show command status (running/exited/error)
- Display exit code on termination
- Combine stdout and stderr or separate

**CLI Examples**:
```bash
# Monitor command output
rtail --command "docker logs -f myapp"

# Short form
rtail -c "dmesg -w"

# Separate stdout/stderr
rtail --command --split-streams "myapp 2>&1"
```

**Configuration Example**:
```toml
[[source]]
type = "command"
command = "docker logs -f myapp"
label = "Docker App"
```

---

### ✅ Auto-Restart Commands

**Description**: Automatically restart commands when they exit.

**Features**:
- Restart on exit (success or failure)
- Configurable restart interval
- Show restart count in status
- Optional delay between restarts
- Clear window on restart (optional)

**CLI Examples**:
```bash
# Restart every 5 seconds
rtail --command "uptime" --restart 5

# Clear window on restart
rtail --command "ps aux" --restart 2 --clear-on-restart
```

**Configuration Example**:
```toml
[[source]]
type = "command"
command = "uptime"
restart_on_exit = true
restart_interval = "5s"
clear_on_restart = false
```

---

### ✅ Diff Mode

**Description**: Show only differences between successive command runs.

**Features**:
- Execute command periodically
- Compare output with previous run
- Highlight added lines (green)
- Highlight removed lines (red)
- Highlight changed lines (yellow)
- Show unified diff format

**CLI Examples**:
```bash
# Show only what changed
rtail --command "ps aux" --diff --interval 2

# With context lines
rtail --command "netstat -an" --diff --diff-context 3 --interval 5
```

**Configuration Example**:
```toml
[[source]]
type = "command"
command = "ps aux"
diff_mode = true
restart_interval = "2s"
diff_context_lines = 0
```

---

### ⚠️ Process Signals

**Description**: Send signals to monitored command processes.

**Features**:
- Interactive signal menu (HUP, TERM, KILL, USR1, USR2)
- Send to specific process or process group
- Show signal result (success/failure)

**Interactive**:
- Press `Y` to open signal menu
- Select signal from list
- Confirm before sending

---

### 💡 Execute on Pattern Match

**Description**: Run external command when log line matches pattern.

**Features**:
- Define regex trigger
- Execute shell command
- Pass matching line as argument
- Debounce (don't execute too frequently)
- Show execution count in status

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"

[[source.triggers]]
pattern = "OutOfMemoryError"
command = "notify-send 'App OOM Error'"
debounce = "60s"
```

---

## 3. Display and Windows

### ✅ Multiple Windows

**Description**: Display multiple log sources in separate windows.

**Features**:
- 2-20 windows (limited by terminal height)
- Each window shows:
  - Status line (filename, stats)
  - Data area (log lines)
  - Split line (visual separator)
- Adjustable window heights
- Hide/show windows
- Swap window positions

**CLI Examples**:
```bash
# Three windows (auto-sized)
rtail file1.log file2.log file3.log

# Custom window heights
rtail --window-height 10 file1.log --window-height 20 file2.log
```

**Interactive**:
- `a` - Add window
- `d` - Delete window
- `s` - Swap two windows
- `z` - Hide/show window
- `u` - Hide all except selected
- `U` - Unhide all

---

### ✅ Vertical Splits (Columns)

**Description**: Split screen into multiple columns to view logs side-by-side.

**Features**:
- 2-4 columns (more gets cramped)
- Configurable column widths
- Multiple windows per column
- Independent scrolling per window
- Visual column separator

**CLI Examples**:
```bash
# 2 columns, equal width
rtail --columns 2 sys1.log sys2.log --next-column app1.log app2.log

# 3 columns, custom widths (40%, 30%, 30%)
rtail --columns 3 --column-widths 40,30,30 ...

# Toggle vertical split interactively
rtail file1.log file2.log  # Then press 'v' to toggle split
```

**Interactive**:
- `v` - Toggle vertical split mode
- `j` - Adjust window sizes

---

### ✅ Status Lines

**Description**: Display metadata about each window.

**Features**:
- Filename or label
- Line count / byte count
- Matched filter count
- Last update timestamp
- Process status (for commands)
- Position (above or below data)
- Color-coded by status

**Display Options**:
- Show/hide status lines
- Position: above or below data window
- Abbreviated filenames (basename only)

**CLI Examples**:
```bash
# Hide status lines
rtail --no-status /var/log/syslog

# Status above data (default: below)
rtail --status-above file.log

# Basename only (not full path)
rtail --basename /very/long/path/to/app.log
```

**Configuration Example**:
```toml
[global]
status_line = "bottom"  # or "top" or "none"
show_basename_only = true
```

---

### ✅ Scrollback Buffer

**Description**: Store historical log lines for review.

**Features**:
- Configurable buffer size (lines or bytes)
- Per-window buffers
- Show dropped line count when full
- Buffer statistics (oldest timestamp, total bytes)
- Optional: buffer only filtered lines (save memory)

**CLI Examples**:
```bash
# 2000 lines per window
rtail --buffer-lines 2000 file.log

# 10MB per window
rtail --buffer-bytes 10485760 file.log

# Buffer only lines that pass filters
rtail --buffer-filtered-only -e "ERROR" file.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"
buffer_lines = 2000
buffer_bytes = 10485760
buffer_mode = "all"  # or "filtered"
```

---

### ✅ Scrollback Mode (Interactive)

**Description**: View and search through buffered history.

**Features**:
- Full-screen scrollback viewer
- Keyboard navigation (arrows, page up/down, home/end)
- Search within scrollback (`/` key)
- Navigate search results (`n` for next)
- Save buffer to file
- Show line numbers
- Timestamp display
- Copy selection (if terminal supports)

**Interactive**:
- `b` - Scrollback for current window
- `B` - Merged scrollback (all windows)
- In scrollback mode:
  - `Up/Down` - Scroll line by line
  - `PgUp/PgDn` - Scroll page by page
  - `Home/End` - Jump to start/end
  - `/` - Search
  - `n` - Next search result
  - `s` - Save to file
  - `q` - Exit scrollback
  - `F9` - Toggle fullscreen

---

### ✅ Auto-Scroll (Follow Tail)

**Description**: Automatically scroll to show newest lines.

**Features**:
- Enabled by default (follow tail)
- Pause auto-scroll to review
- Resume with keypress
- Visual indication of paused state
- Independent per window or global

**Interactive**:
- `P` - Pause/resume selected window
- `p` - Pause/resume all windows
- Paused indicator in status line

---

### ⚠️ Window Focus and Navigation

**Description**: Navigate between windows efficiently.

**Features**:
- Arrow keys to change focus
- Tab/Shift-Tab to cycle
- Number keys (1-9) for direct jump
- Visual focus indicator (highlighted border)
- Mouse click to focus (if terminal supports)

**Interactive**:
- `Up/Down` - Navigate windows vertically
- `Left/Right` - Navigate columns (if split)
- `Tab` - Next window
- `Shift-Tab` - Previous window
- `1-9` - Jump to window N

---

### 💡 Window Statistics Display

**Description**: Show detailed statistics about windows.

**Features**:
- Total lines processed
- Total bytes processed
- Lines per second (current rate)
- Filter match counts
- Time since last line
- Dropped line count (buffer full)

**Interactive**:
- `t` - Show statistics table
- `i` - Show detailed info

---

### 💡 Screen Dump

**Description**: Save screen contents to file.

**Features**:
- Capture current display (all windows)
- Include or exclude colors (ANSI codes)
- Timestamp in filename
- Human-readable format

**Interactive**:
- `g` - Generate screen dump to file

---

### ⛔ Mail Notification (Excluded)

**Rationale**: Email clients handle notifications; terminal tools shouldn't mix concerns.

---

### ⛔ Xterm Title Manipulation (Excluded)

**Rationale**: Modern terminal emulators handle this automatically via OSC sequences.

---

## 4. Filtering and Search

### ✅ Regex Filtering (Positive)

**Description**: Show only lines matching specific patterns.

**Features**:
- Multiple regex patterns (OR logic)
- Case-sensitive or insensitive
- Compiled regex (fast matching)
- Match count in status line
- Interactive filter editing

**CLI Examples**:
```bash
# Show only ERROR or WARN lines
rtail -e "ERROR|WARN" /var/log/app.log

# Case-insensitive
rtail -e "(?i)error" /var/log/app.log

# Multiple filters (OR logic)
rtail -e "ERROR" -e "FATAL" /var/log/app.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"
filters = ["ERROR|WARN|FATAL"]
case_insensitive = false
```

---

### ✅ Regex Filtering (Negative)

**Description**: Hide lines matching specific patterns.

**Features**:
- Inverse/exclude filters
- Combine with positive filters (positive first, then negative)
- Useful for removing noise

**CLI Examples**:
```bash
# Hide DEBUG lines
rtail --exclude "^DEBUG" /var/log/app.log

# Show ERROR but hide known issues
rtail -e "ERROR" --exclude "Connection reset" /var/log/app.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"
filters = ["ERROR|WARN"]
exclude = ["DEBUG", "^INFO.*Connection reset"]
```

---

### ✅ Highlight Pattern Matches

**Description**: Color matching patterns without filtering.

**Features**:
- Highlight matches in different color
- Multiple highlight patterns with different colors
- Combine with filtering (highlight within filtered results)

**CLI Examples**:
```bash
# Highlight ERROR in red
rtail --highlight "ERROR:red" /var/log/app.log

# Multiple highlights
rtail --highlight "ERROR:red" --highlight "WARN:yellow" /var/log/app.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"

[[source.highlights]]
pattern = "ERROR"
color = "red"

[[source.highlights]]
pattern = "WARN"
color = "yellow"
```

---

### ✅ Interactive Filter Editing

**Description**: Add, edit, or remove filters without restarting.

**Features**:
- Add new filter
- Edit existing filter
- Delete filter
- Reorder filters (priority)
- Preview filter matches before applying

**Interactive**:
- `e` - Edit regex filters
- In filter menu:
  - `a` - Add filter
  - `e` - Edit filter
  - `d` - Delete filter
  - `U/D` - Move filter up/down
  - `r` - Reset match counter

---

### ✅ Global Search

**Description**: Search for pattern across all windows.

**Features**:
- Search all log sources simultaneously
- Display results in merged view
- Show source identification for each match
- Navigate between matches
- Save search results

**Interactive**:
- `/` - Global search mode
- Enter pattern and press Enter
- Results shown in new merged window
- `n` - Next match
- `N` - Previous match

---

### ✅ Highlight Pattern (All Windows)

**Description**: Highlight pattern in all windows without creating search result window.

**Features**:
- Apply highlight to all visible windows
- Persistent until cleared
- Different from search (doesn't create result window)

**Interactive**:
- `?` - Highlight pattern in all windows
- Enter pattern
- Pattern highlighted until cleared

---

### ✅ Case Sensitivity Toggle

**Description**: Switch between case-sensitive and case-insensitive matching.

**Features**:
- Global toggle for all filters and searches
- Per-filter override in config
- Indicator in status line

**Interactive**:
- `I` - Toggle case sensitivity

---

### ✅ Search History

**Description**: Recall previous search patterns.

**Features**:
- Store last N searches (configurable)
- Navigate history with arrow keys
- Persistent across sessions (optional)

**Interactive**:
- In search prompt, press `Up/Down` to recall history

---

### ⚠️ Filter Schemes

**Description**: Predefined, reusable sets of filters.

**Features**:
- Define named filter schemes in config
- Apply scheme by name
- Share schemes across sources
- Override with CLI filters

**Configuration Example**:
```toml
[filter_scheme.errors_only]
filters = ["ERROR|FATAL|CRITICAL"]
exclude = ["DEBUG", "TRACE"]

[[source]]
type = "file"
path = "/var/log/app.log"
filter_scheme = "errors_only"
```

**CLI Example**:
```bash
rtail --filter-scheme errors_only /var/log/app.log
```

---

### ⚠️ Strip Parts of Lines

**Description**: Remove portions of log lines to reduce clutter.

**Features**:
- Strip by regex (remove matching parts)
- Strip by character range (remove first/last N chars)
- Strip by column (remove specific delimited field)
- Strip before filtering and coloring

**CLI Examples**:
```bash
# Remove first 20 characters (timestamp)
rtail --strip-range 0-20 /var/log/app.log

# Remove IP addresses
rtail --strip-regex '\d{1,3}(\.\d{1,3}){3}' /var/log/access.log

# Remove 3rd column (delimiter: ':')
rtail --strip-column ':' 3 /var/log/syslog
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"

[source.strip]
type = "range"
start = 0
end = 20
```

---

### ⚠️ Show Only Regex Substrings

**Description**: Keep only the parts of lines that match regex.

**Features**:
- Extract specific fields using capture groups
- Useful for condensing verbose logs
- Combine multiple captures

**CLI Example**:
```bash
# Show only error messages (not full line)
rtail --extract "ERROR: (.*)" /var/log/app.log
```

---

### 💡 Execute on Match

**Description**: Run external command when line matches pattern.

**(See Command Execution section)**

---

### 💡 Beep on Match

**Description**: Audio notification when pattern matches.

**Features**:
- Configurable beep interval (debounce)
- Per-pattern beep config
- System bell or command execution

**CLI Example**:
```bash
# Beep on ERROR
rtail --beep-on "ERROR" /var/log/app.log
```

---

## 5. Coloring and Formatting

### ✅ Color Schemes

**Description**: Predefined colorization rules for common log formats.

**Features**:
- 50+ predefined schemes (syslog, apache, ssh, docker, etc.)
- Auto-detect format by filename
- Apply scheme per-window or globally
- Regex-based colorization
- Support for 256-color and 24-bit color terminals

**CLI Examples**:
```bash
# Apply syslog scheme
rtail --color-scheme syslog /var/log/syslog

# Auto-detect
rtail --color-scheme auto /var/log/syslog

# Apply to all files
rtail --color-scheme-all syslog file1.log file2.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/syslog"
color_scheme = "syslog"

# Auto-apply by filename pattern
[color_scheme_mapping]
".*syslog.*" = "syslog"
".*apache.*access.*" = "apache_access"
```

---

### ✅ Regex-Based Coloring

**Description**: Color lines or substrings based on regex patterns.

**Features**:
- Match entire line or substring only
- Multiple patterns with different colors
- Priority ordering (first match wins)
- Conditional coloring (value comparisons)

**Configuration Example**:
```toml
[color_scheme.custom]

[[color_scheme.custom.patterns]]
pattern = "^.* ERROR.*"
match_type = "full_line"
foreground = "red"
background = "black"
bold = true

[[color_scheme.custom.patterns]]
pattern = "^.* WARN.*"
match_type = "full_line"
foreground = "yellow"

[[color_scheme.custom.patterns]]
pattern = "\d{4}-\d{2}-\d{2}"
match_type = "substring"
foreground = "blue"
```

---

### ✅ Color Attributes

**Description**: Apply text attributes in addition to colors.

**Supported Attributes**:
- **Bold**: Heavier font weight
- **Underline**: Underlined text
- **Reverse**: Swap foreground/background
- **Blink**: Blinking text (if terminal supports)
- **Dim**: Dimmed intensity

**Configuration Example**:
```toml
[[color_scheme.custom.patterns]]
pattern = "CRITICAL"
foreground = "red"
bold = true
underline = true
```

---

### ✅ 256-Color Support

**Description**: Use extended color palette for detailed colorization.

**Features**:
- 256 colors (if terminal supports)
- RGB color specification
- Named colors (red, blue, etc.)
- Auto-detection of terminal capabilities
- Graceful degradation to 16 colors

**Configuration Example**:
```toml
[[color_scheme.custom.patterns]]
pattern = "ERROR"
foreground = { rgb = [255, 0, 0] }  # Bright red
background = { rgb = [30, 30, 30] }  # Dark gray
```

---

### ✅ Interactive Color Editing

**Description**: Modify colors at runtime.

**Features**:
- Change colors for specific patterns
- Add new color rules
- Preview changes before applying
- Save changes to config (optional)

**Interactive**:
- `c` - Color editing menu
- Select pattern to edit
- Choose new colors from palette
- Apply or revert

---

### ⚠️ Terminal Emulation

**Description**: Interpret ANSI/VT100 escape codes in log input.

**Features**:
- Parse ANSI color codes
- Handle cursor positioning (limited)
- Strip unknown escape sequences
- Useful for colored command output

**CLI Example**:
```bash
# Interpret colors from command output
rtail --terminal-emulation xterm --command "ls --color=always"
```

---

### ⚠️ Color by Field

**Description**: Colorize specific delimited fields differently.

**Features**:
- Specify delimiter (space, colon, comma, etc.)
- Color specific field numbers
- Different colors per field

**CLI Example**:
```bash
# Color 2nd field (after ':') in yellow
rtail --color-field ':' 2 yellow /var/log/syslog
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/syslog"

[source.field_colors]
delimiter = ":"
colors = [
    { field = 1, color = "blue" },    # Timestamp
    { field = 3, color = "green" },   # Process name
    { field = 5, color = "white" }    # Message
]
```

---

### ⚠️ Scheme Auto-Selection

**Description**: Automatically apply color scheme based on filename pattern.

**Features**:
- Map regex patterns to schemes
- Apply on file open
- Override with CLI

**Configuration Example**:
```toml
[color_scheme_mapping]
".*syslog.*" = "syslog"
".*apache.*access.*" = "apache_access"
".*apache.*error.*" = "apache_error"
".*\\.json$" = "json"
```

---

### 💡 Alternating Line Colors

**Description**: Alternate background color for visual separation.

**Features**:
- Zebra striping (every other line)
- Configurable colors
- Per-window or global

**Configuration Example**:
```toml
[global]
alternating_lines = true
alt_color_1 = { rgb = [20, 20, 20] }
alt_color_2 = { rgb = [30, 30, 30] }
```

---

### ⛔ RGB Color Editing (Excluded)

**Rationale**: Config-based hex/RGB colors sufficient; interactive RGB editing adds UI complexity.

---

## 6. Configuration

### ✅ TOML Configuration File

**Description**: Native TOML-based configuration.

**Features**:
- Structured, human-readable format
- Schema validation
- Comments supported
- Nested configuration
- Arrays and tables

**Location**: `~/.config/rtail/config.toml` or `${XDG_CONFIG_HOME}/rtail/config.toml`

**Example Structure**:
```toml
[global]
buffer_lines = 2000
status_line = "bottom"
follow_all = true

[[source]]
type = "file"
path = "/var/log/syslog"
color_scheme = "syslog"

[[source]]
type = "command"
command = "docker logs -f app"
restart_on_exit = true
```

---

### ✅ Command-Line Overrides

**Description**: CLI arguments override config file settings.

**Features**:
- Explicit precedence: CLI > config file > defaults
- Merge semantics (add sources, not replace)
- Override global settings with CLI flags

**Example**:
```bash
# Config has buffer_lines = 2000, override to 5000
rtail --buffer-lines 5000 /var/log/app.log
```

---

### ✅ Color Scheme Definitions

**Description**: Define custom color schemes in config.

**(See Coloring section)**

---

### ✅ Filter Scheme Definitions

**Description**: Define reusable filter sets in config.

**(See Filtering section)**

---

### ✅ Key Binding Configuration

**Description**: Customize keyboard shortcuts.

**Features**:
- Remap any command to different key
- Multi-key sequences supported
- Vim-like bindings available
- Validate for conflicts

**Configuration Example**:
```toml
[keybindings]
quit = ["q", "Q", "Ctrl+C"]
search = ["/", "Ctrl+F"]
scrollback = ["b", "Ctrl+B"]
add_window = ["a", "Ctrl+A"]
delete_window = ["d", "Ctrl+D"]
pause_all = ["p", "Space"]
```

---

### ⚠️ Legacy Config Parser

**Description**: Read and interpret old multitail.conf files.

**Features**:
- Parse line-based directives
- Convert to internal TOML structure
- Warn about unsupported directives
- Suggest TOML equivalents

**CLI Example**:
```bash
# Use legacy config
rtail --config ~/.multitailrc
```

---

### ⚠️ Config Conversion Tool

**Description**: Migrate legacy config to TOML.

**Features**:
- Parse multitail.conf
- Generate equivalent TOML
- Add comments explaining mappings
- Validate generated TOML

**CLI Example**:
```bash
# Convert config
rtail --convert-config ~/.multitailrc > ~/.config/rtail/config.toml
```

---

### ⚠️ Include Files

**Description**: Split configuration across multiple files.

**Features**:
- Include directive in main config
- Relative or absolute paths
- Prevent circular includes
- Useful for sharing color schemes

**Configuration Example**:
```toml
# Main config
include = [
    "~/.config/rtail/colors.toml",
    "~/.config/rtail/filters.toml"
]
```

---

### 💡 Per-File Settings

**Description**: Apply different settings to different file patterns.

**(Covered in source-specific config)**

---

### 💡 Config Reload

**Description**: Reload configuration without restarting.

**Features**:
- Watch config file for changes
- Reload on SIGHUP
- Apply new settings without losing buffers
- Show reload confirmation

**Interactive**:
- Send SIGHUP: `kill -HUP $(pidof rtail)`
- Or internal command (if implemented)

---

### ⛔ Bind External Commands (Excluded)

**Rationale**: Security risk; better to use terminal multiplexer or external scripts.

---

### ⛔ Shell Configuration (Excluded)

**Rationale**: Use system default shell ($SHELL); no need for config option.

---

## 7. Network Features

### ⚠️ Syslog Server (TCP/UDP)

**Description**: Act as syslog receiver for remote logging.

**Features**:
- Listen on TCP and UDP ports
- Concurrent connections (TCP)
- Parse RFC 3164 (BSD syslog)
- Parse RFC 5424 (new syslog)
- Show remote hostname in status
- Apply filters and colors

**CLI Example**:
```bash
# Listen on UDP port 514 and TCP port 1514
rtail --syslog-udp 0.0.0.0:514 --syslog-tcp 0.0.0.0:1514
```

**Configuration Example**:
```toml
[[source]]
type = "syslog_server"
protocol = "udp"
bind = "0.0.0.0:514"

[[source]]
type = "syslog_server"
protocol = "tcp"
bind = "0.0.0.0:1514"
```

---

### 💡 TLS Support for Syslog

**Description**: Encrypted syslog transmission.

**Features**:
- TLS 1.2+ support
- Certificate validation
- Mutual TLS (optional)

**Configuration Example**:
```toml
[[source]]
type = "syslog_server"
protocol = "tcp"
bind = "0.0.0.0:6514"
tls = true
cert = "/etc/rtail/server.crt"
key = "/etc/rtail/server.key"
```

---

### ⛔ Redirect to Syslog (Excluded)

**Rationale**: Better handled by dedicated log forwarding tools (rsyslog, syslog-ng, fluent-bit).

---

## 8. Interactive Features

### ✅ Context-Sensitive Help

**Description**: Built-in help system.

**Features**:
- F1 for help
- Help varies by current mode (normal, scrollback, search)
- Keyboard shortcut reference
- Command examples

**Interactive**:
- `F1` - Show help
- `?` - Help (alternative)

---

### ✅ Keyboard Shortcuts

**Description**: Single-key commands for efficiency.

**(See Key Bindings section)**

**Key Commands**:
- `q/Q` - Quit
- `a` - Add window
- `d` - Delete window
- `s` - Swap windows
- `b` - Scrollback
- `/` - Search
- `e` - Edit filters
- `c` - Change colors
- `p/P` - Pause
- `v` - Toggle vertical split
- `r/Ctrl+L` - Redraw screen

---

### ✅ Pause and Resume

**Description**: Temporarily stop log scrolling.

**(See Display section)**

---

### ✅ Line Wrap Modes

**Description**: Control how long lines are displayed.

**Modes**:
- **Truncate Left**: Show right side, cut left
- **Truncate Right**: Show left side, cut right (default)
- **Word Wrap**: Break at word boundaries
- **Character Wrap**: Break at character boundaries
- **No Wrap + Horizontal Scroll**: View long lines by scrolling

**CLI Example**:
```bash
# Word wrap
rtail --wrap word /var/log/app.log

# No wrap, enable horizontal scroll
rtail --wrap none --horizontal-scroll /var/log/app.log
```

**Interactive**:
- `y` - Cycle wrap modes
- In scrollback with no-wrap: `Left/Right` arrows to scroll horizontally

---

### ✅ Horizontal Scrolling

**Description**: View lines that exceed terminal width.

**Features**:
- Left/Right arrow keys to scroll
- Show position indicator
- Jump to start/end of line

**Interactive** (in scrollback with wrap=none):
- `Left/Right` - Scroll horizontally
- `Home/End` - Jump to line start/end

---

### ⚠️ Session Scripts

**Description**: Generate script to recreate current session.

**Features**:
- Capture all sources, filters, colors
- Capture layout (columns, window sizes)
- Generate runnable shell script
- Optionally save as TOML config instead

**Interactive**:
- `w` - Write session script
- Choose format (shell script or TOML)
- Specify output filename

**Example Output**:
```bash
#!/bin/bash
# Generated by RTAIL on 2025-01-27 10:30:00
rtail --columns 2 \
      --color-scheme syslog /var/log/syslog \
      --filter "ERROR|WARN" \
      --next-column \
      --color-scheme apache /var/log/apache2/access.log
```

---

### ⚠️ Window Idle Detection

**Description**: Automatically close windows with no activity.

**(See File Operations section)**

---

### 💡 Heartbeat Indicator

**Description**: Visual keepalive to prevent SSH timeout.

**Features**:
- Periodic marker (every N seconds)
- Configurable interval
- Minimal visual intrusion
- Optional (disabled by default)

**CLI Example**:
```bash
# Show heartbeat every 60 seconds
rtail --heartbeat 60 /var/log/app.log
```

---

### 💡 Tab Width Configuration

**Description**: Control TAB character expansion.

**Features**:
- Configurable width (default: 8 spaces)
- Per-source or global

**CLI Example**:
```bash
# 4-space tabs
rtail --tab-width 4 /var/log/app.log
```

**Configuration Example**:
```toml
[global]
tab_width = 4
```

---

### 💡 Label Prefix

**Description**: Prepend custom text to each line.

**Features**:
- Useful for identifying sources in merged view
- Custom per source
- Colored labels

**CLI Example**:
```bash
# Prefix with hostname
rtail --label "server1:" /var/log/app.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"
label = "APP"
label_color = "cyan"
```

---

### 💡 Subwindow ID Display

**Description**: Show source markers in merged windows.

**Features**:
- Prepend line with source ID
- Toggle on/off
- Useful for debugging merges

**Interactive**:
- `Ctrl+T` - Toggle subwindow ID display

---

### 💡 Marker Lines

**Description**: Insert visual separators.

**Features**:
- Manual markers (number keys 0-9)
- Periodic automatic markers
- Markers on file switches (merged mode)
- Timestamp in markers

**CLI Example**:
```bash
# Automatic marker every 5 minutes
rtail --mark-interval 300 /var/log/app.log

# Marker when switching files (wildcard/merge mode)
rtail --mark-on-switch --wildcard "*.log"
```

**Interactive**:
- `0-9` - Insert marker line with that number

---

### ⛔ Conversion Schemes (Excluded)

**Rationale**: Modern log tools (jq, etc.) handle preprocessing better; adds DNS lookups (slow), timestamp parsing complexity.

---

### ⛔ Clipboard Integration (Excluded)

**Rationale**: Modern terminals have built-in selection copy; platform-specific dependencies.

---

### ⛔ Terminal Mode (Excluded)

**Rationale**: Complex, limited functionality; users should use proper terminal or tmux.

---

## 9. Output Redirection

### ⚠️ Tee to File

**Description**: Write output to file while displaying.

**Features**:
- Write filtered or unfiltered output
- Append or overwrite mode
- Multiple output files
- Rotation of output files (optional)

**CLI Example**:
```bash
# Save filtered output
rtail -e "ERROR" /var/log/app.log --tee errors.log

# Save unfiltered
rtail -e "ERROR" /var/log/app.log --tee-all full.log
```

---

### ⚠️ Pipe to Command

**Description**: Send output to external program.

**Features**:
- Pipe filtered or unfiltered output
- Connect to stdin of command
- Show command exit status

**CLI Example**:
```bash
# Count ERROR lines
rtail -e "ERROR" /var/log/app.log --pipe "wc -l"

# Send to analysis script
rtail /var/log/app.log --pipe "./analyze.sh"
```

---

### ⛔ Redirect to Syslog (Excluded)

**(See Network Features section)**

---

## 10. File and Process Management

### ✅ Restart Windows

**Description**: Restart file monitoring or command execution.

**Interactive**:
- `R` - Restart selected window
- Reopens file or restarts command
- Clears buffer (optional)

---

### ✅ Close Windows

**Description**: Remove window.

**Interactive**:
- `d` - Delete/close window
- Prompts for confirmation
- Frees buffer memory

---

### ⚠️ Truncate Log Files

**Description**: Truncate monitored file to zero.

**Features**:
- Confirmation prompt
- Only works on files (not commands)
- Continues monitoring after truncation

**Interactive**:
- `T` - Truncate file
- Confirm with 'yes'

---

### ⚠️ Wipe Window Display

**Description**: Clear window display without clearing buffer.

**Features**:
- Visual clear (buffer intact)
- Useful for reducing clutter
- Clear one or all windows

**Interactive**:
- `o` - Wipe selected window
- `O` - Wipe all windows

---

### ⚠️ Process Signals

**(See Command Execution section)**

---

### 💡 Hide "Window Closed" Popups

**Description**: Suppress notifications when windows close.

**CLI Example**:
```bash
# Silent window closes
rtail --quiet-close /var/log/*.log
```

---

## 11. Timestamps and Metadata

### ⚠️ Add Timestamps

**Description**: Prepend timestamp to each line.

**Features**:
- Configurable format (strftime)
- Separate color for timestamps
- Show time since previous line (delta)

**CLI Example**:
```bash
# Add timestamps
rtail --timestamp /var/log/app.log

# Custom format
rtail --timestamp --timestamp-format "%Y-%m-%d %H:%M:%S" /var/log/app.log
```

**Configuration Example**:
```toml
[[source]]
type = "file"
path = "/var/log/app.log"
add_timestamp = true
timestamp_format = "%Y-%m-%d %H:%M:%S"
timestamp_color = "blue"
```

---

### 💡 Markerline Timestamps

**Description**: Add timestamps to marker lines.

**(See Marker Lines section)**

---

### 💡 Abbreviate Filesize

**Description**: Show KB/MB/GB in statistics instead of bytes.

**Configuration Example**:
```toml
[global]
abbreviate_filesize = true
```

---

## Summary Statistics

### Feature Count by Priority

- **CORE Features**: ~60 features
- **IMPORTANT Features**: ~30 features
- **OPTIONAL Features**: ~20 features
- **EXCLUDED Features**: ~15 features

**Total**: ~125 feature areas documented

### Implementation Priority

1. **Phase 1 (MVP)**: CORE features only
2. **Phase 2**: IMPORTANT features
3. **Phase 3**: OPTIONAL features
4. **Never**: EXCLUDED features (with documented alternatives)

### Cross-Reference

- **Feature Triage**: See `feature-triage.md` for exclusion rationale
- **User Stories**: See `user-stories.md` for user-centric descriptions
- **Architecture**: See `rtail-architecture.md` for implementation approach
- **Migration**: See `migration-guide.md` for multitail compatibility

---

## Appendix: Feature Comparison

### RTAIL vs Multitail

| Category | Multitail | RTAIL |
|----------|-----------|-------|
| File Operations | ~15 features | ~12 features (excl. remote SSH) |
| Command Execution | ~7 features | ~7 features |
| Display/Windows | ~15 features | ~13 features (excl. mail, xterm title) |
| Filtering | ~12 features | ~12 features |
| Coloring | ~10 features | ~10 features (excl. RGB editor) |
| Configuration | ~10 features | ~10 features (TOML + legacy) |
| Network | ~3 features | ~2 features (excl. syslog redirect) |
| Interactive | ~15 features | ~12 features (excl. conversion, clipboard, terminal mode) |
| Output Redirection | ~4 features | ~2 features (excl. syslog redirect) |
| **Total** | **~130 features** | **~110 features (85%)** |

### Modern Improvements

RTAIL adds these modern features:
- Async I/O (better performance)
- Native file watching (no tail subprocess)
- Better error messages (Rust Result types)
- Cross-platform (Windows via WSL or native)
- Better testing (TDD approach)
- Package ecosystem (cargo, crates.io)
