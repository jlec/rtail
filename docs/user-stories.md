# RTAIL User Stories and Requirements

## Purpose

This document translates the technical feature inventory into user-centric stories that describe what users want to accomplish with RTAIL. These stories drive implementation priorities and acceptance criteria.

## User Personas

### 1. System Administrator (Sarah)
- **Context**: Manages 20+ Linux servers, monitors system logs for errors
- **Needs**: Quick issue detection, filter noise, correlate events across logs
- **Skills**: Expert with command-line tools, shell scripting, regex
- **Pain Points**: Log files scattered across servers, too much noise in logs

### 2. Application Developer (Dev)
- **Context**: Develops microservices, debugs local development environment
- **Needs**: Monitor multiple service logs simultaneously, follow code execution
- **Skills**: Comfortable with terminals, uses grep/tail regularly
- **Pain Points**: Context switching between terminal tabs, lost log history

### 3. DevOps Engineer (Ops)
- **Context**: Manages CI/CD pipelines, monitors deployment health
- **Needs**: Real-time monitoring during deployments, automated alerting
- **Skills**: Infrastructure as code, log aggregation systems, scripting
- **Pain Points**: Need both real-time view and historical context

### 4. Security Analyst (Sec)
- **Context**: Investigates security incidents, analyzes access logs
- **Needs**: Pattern detection, anomaly identification, audit trail
- **Skills**: Expert in log analysis, regex, security patterns
- **Pain Points**: Volume of data, false positives, correlation complexity

## Core Use Cases

### UC1: Monitor Multiple Log Files Simultaneously

**As Sarah the SysAdmin**, I want to monitor multiple log files in separate windows so I can see what's happening across my system in real-time.

**Acceptance Criteria**:
- Display 2-10 log files in separate horizontal windows
- Each window shows the filename and current status
- Automatically scroll to show new lines as they arrive
- Handle log rotation gracefully (follow filename, not file descriptor)
- Configurable initial lines to show (default: last 10 lines)

**Priority**: CORE

**Example Command**:
```bash
rtail -f /var/log/syslog /var/log/auth.log /var/log/apache2/error.log
```

---

### UC2: Filter Out Noise from Logs

**As Dev the Developer**, I want to filter logs to show only lines matching specific patterns so I can focus on relevant information without noise.

**Acceptance Criteria**:
- Apply regex filters to show only matching lines
- Apply inverse filters to hide matching lines (e.g., hide DEBUG)
- Stack multiple filters (AND/OR logic)
- Add/remove filters interactively without restarting
- Show filter match count in status line

**Priority**: CORE

**Example Commands**:
```bash
# Show only ERROR and WARN lines
rtail -e "ERROR|WARN" /var/log/app.log

# Hide DEBUG lines
rtail -ev "^DEBUG" /var/log/app.log

# Multiple filters
rtail -e "ERROR" -ev "Connection reset" /var/log/app.log
```

---

### UC3: Colorize Logs by Severity

**As Ops the DevOps Engineer**, I want logs automatically colorized by severity level so I can quickly spot errors and warnings visually.

**Acceptance Criteria**:
- Predefined color schemes for common formats (syslog, Apache, nginx, etc.)
- Highlight ERROR in red, WARN in yellow, INFO in white
- Apply colors based on regex patterns
- Support custom color schemes via config
- 256-color support for detailed colorization

**Priority**: CORE

**Example Commands**:
```bash
# Auto-detect and colorize syslog
rtail --color-scheme syslog /var/log/syslog

# Colorize Apache logs
rtail --color-scheme apache /var/log/apache2/access.log
```

---

### UC4: Search Across All Logs

**As Sec the Security Analyst**, I want to search for patterns across all monitored logs so I can find relevant events quickly.

**Acceptance Criteria**:
- Global search command (/) that searches all windows
- Display results in merged view with source identification
- Navigate between search results
- Case-sensitive and case-insensitive modes
- Search history with recall

**Priority**: CORE

**Interactive**:
- Press `/` to enter search mode
- Type pattern and press Enter
- See results from all logs merged
- Press `n` for next occurrence

---

### UC5: Review Historical Log Data (Scrollback)

**As Dev the Developer**, I want to scroll back through buffered log history so I can review what happened before I started monitoring.

**Acceptance Criteria**:
- Configurable buffer size (lines or bytes)
- Interactive scrollback mode with keyboard navigation
- Search within scrollback buffer
- Save scrollback to file
- Show dropped line count when buffer full

**Priority**: CORE

**Interactive**:
- Press `b` to enter scrollback for one window
- Press `B` for merged scrollback across all windows
- Use arrow keys, Page Up/Down to navigate
- Press `/` to search within scrollback
- Press `s` to save buffer to file

---

### UC6: Monitor Command Output in Real-Time

**As Dev the Developer**, I want to monitor output from commands (not just files) so I can watch live processes like `tail`, `docker logs`, or custom scripts.

**Acceptance Criteria**:
- Execute command and display output in window
- Restart command automatically when it exits
- Show command status (running/exited/error)
- Merge multiple command outputs
- Diff mode: show only changes between runs

**Priority**: CORE

**Example Commands**:
```bash
# Monitor Docker logs
rtail --command "docker logs -f myapp"

# Watch command output with auto-restart every 5 seconds
rtail --command "uptime" --restart 5

# Diff mode: show only what changed
rtail --command "ps aux" --diff --restart 2
```

---

### UC7: Split Screen for Multiple Log Groups

**As Sarah the SysAdmin**, I want to split the screen vertically so I can group related logs side-by-side.

**Acceptance Criteria**:
- Vertical split into 2-4 columns
- Configurable column widths
- Horizontal windows within each column
- Interactive resize and rearrange
- Save/restore layouts

**Priority**: CORE

**Example Commands**:
```bash
# 2 columns: system logs | application logs
rtail --columns 2 \
  /var/log/syslog /var/log/auth.log \
  --next-column \
  /var/log/app.log /var/log/app-error.log

# 3 columns with custom widths (40%, 30%, 30%)
rtail --columns 3 --column-widths 40,30,30 ...
```

---

### UC8: Merge Multiple Sources into One View

**As Ops the DevOps Engineer**, I want to merge multiple log sources into a single interleaved view so I can see chronological order across services.

**Acceptance Criteria**:
- Merge multiple files into one window
- Show source identifier for each line (filename or label)
- Timestamp-based ordering (if timestamps parseable)
- Toggle source ID display
- Color by source for visual distinction

**Priority**: CORE

**Example Commands**:
```bash
# Merge three service logs
rtail --merge service1.log service2.log service3.log

# With custom labels
rtail --merge --label "API" api.log --label "Worker" worker.log

# Show source IDs
rtail --merge --show-source-id service*.log
```

---

### UC9: Configure via Config File

**As Sarah the SysAdmin**, I want to define my log monitoring setup in a config file so I can reproduce my environment easily.

**Acceptance Criteria**:
- TOML-based configuration format
- Define sources (files, commands)
- Define filters and color schemes
- Define layouts and window arrangements
- Command-line overrides config
- Support legacy multitail.conf format (read-only)

**Priority**: CORE

**Example Config** (`~/.config/rtail/config.toml`):
```toml
[global]
buffer_lines = 2000
status_line = "bottom"

[[source]]
type = "file"
path = "/var/log/syslog"
label = "System"
color_scheme = "syslog"

[[source]]
type = "file"
path = "/var/log/auth.log"
label = "Auth"
color_scheme = "syslog"

[[source]]
type = "command"
command = "docker logs -f myapp"
label = "MyApp"
restart_on_exit = true

[filter]
include = ["ERROR", "WARN", "FATAL"]
exclude = ["DEBUG"]
```

---

### UC10: Monitor Files that Don't Exist Yet

**As Dev the Developer**, I want RTAIL to wait for log files that don't exist yet so I can start monitoring before a service creates its log file.

**Acceptance Criteria**:
- Retry opening files that don't exist
- Show "waiting for file" status
- Automatically open file when it appears
- Configurable retry interval

**Priority**: CORE

**Example Command**:
```bash
# Wait for file to be created
rtail --retry /var/log/newapp.log
```

---

## Important Use Cases

### UC11: Auto-Follow Newest Log File (Wildcards)

**As Sarah the SysAdmin**, I want to automatically follow the newest log file matching a pattern so I can monitor rotated logs without manual intervention.

**Acceptance Criteria**:
- Monitor wildcard pattern (e.g., `app-*.log`)
- Automatically switch to newest matching file
- Configurable check interval
- Show current file in status line

**Priority**: IMPORTANT

**Example Command**:
```bash
# Follow newest log-YYYYMMDD.log file, check every 10 seconds
rtail --wildcard --interval 10 "/var/log/app-*.log"
```

---

### UC12: Act as Syslog Server

**As Ops the DevOps Engineer**, I want RTAIL to act as a syslog server so I can monitor logs from remote systems without file access.

**Acceptance Criteria**:
- Listen on TCP and UDP ports
- Parse RFC 3164 (BSD syslog) format
- Parse RFC 5424 (new syslog) format
- Display remote hostname in status
- Apply filters and colors to network logs

**Priority**: IMPORTANT

**Example Command**:
```bash
# Listen on port 514 (UDP) and 1514 (TCP)
rtail --syslog-server 0.0.0.0:514 --syslog-tcp 0.0.0.0:1514
```

---

### UC13: Diff Mode for Command Monitoring

**As Ops the DevOps Engineer**, I want to see only the differences between successive command runs so I can spot changes quickly.

**Acceptance Criteria**:
- Execute command periodically
- Compare output with previous run
- Show only added/removed/changed lines
- Highlight differences in color
- Configurable interval

**Priority**: IMPORTANT

**Example Command**:
```bash
# Watch process list, show only changes every 5 seconds
rtail --command "ps aux" --diff --interval 5
```

---

### UC14: Save and Restore Sessions

**As Sarah the SysAdmin**, I want to save my current RTAIL session configuration so I can reproduce it later.

**Acceptance Criteria**:
- Export current session to shell script
- Script includes all files, filters, colors, layout
- Run script to recreate exact session
- Optionally save as config file

**Priority**: IMPORTANT

**Interactive**:
- Press `w` to write session script
- Generates `rtail-session.sh` with current setup
- Run `./rtail-session.sh` to reproduce

---

### UC15: Strip Noise from Log Lines

**As Dev the Developer**, I want to remove repetitive parts of log lines so I can focus on the message content.

**Acceptance Criteria**:
- Strip by regex (remove matching parts)
- Strip by column (remove specific delimited fields)
- Strip by character range
- Apply strip before filtering and coloring

**Priority**: IMPORTANT

**Example Commands**:
```bash
# Remove timestamps (first 20 characters)
rtail --strip-range 0-20 /var/log/app.log

# Remove PID column from syslog
rtail --strip-column ':' 3 /var/log/syslog

# Remove IP addresses
rtail --strip-regex '\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}' /var/log/access.log
```

---

## Optional Use Cases

### UC16: Visual Markers and Timestamps

**As Sec the Security Analyst**, I want to insert visual markers and timestamps so I can annotate my log review session.

**Acceptance Criteria**:
- Press number key (0-9) to insert marker line
- Marker shows timestamp and sequence number
- Periodic automatic markers (configurable interval)
- Markers on file switches (merged mode)

**Priority**: OPTIONAL

**Interactive**:
- Press `1` to insert "=== Marker 1: 2025-01-27 10:23:45 ==="
- Configure: `--mark-interval 300` for marker every 5 minutes

---

### UC17: Window Idle Detection and Auto-Close

**As Ops the DevOps Engineer**, I want windows monitoring inactive files to automatically close so I don't waste screen space on silent logs.

**Acceptance Criteria**:
- Track time since last line received per window
- Close window after configurable idle timeout
- Show notification before closing (optional)
- Exclude specific windows from auto-close

**Priority**: OPTIONAL

**Example Command**:
```bash
# Close windows idle for 600 seconds (10 minutes)
rtail --close-idle 600 /var/log/*.log
```

---

### UC18: Output Redirection (Tee)

**As Dev the Developer**, I want to save filtered log output to a file while viewing it so I can analyze it later.

**Acceptance Criteria**:
- Write to file while displaying (like tee)
- Write filtered output or unfiltered output
- Pipe to external command
- Multiple outputs per source

**Priority**: OPTIONAL

**Example Commands**:
```bash
# Save filtered output to file
rtail -e "ERROR" /var/log/app.log --tee filtered-errors.log

# Pipe to external command
rtail /var/log/access.log --pipe "grep -v 'bot' | wc -l"
```

---

### UC19: Pause and Resume Monitoring

**As Sarah the SysAdmin**, I want to pause log scrolling temporarily so I can read current screen without new lines pushing it away.

**Acceptance Criteria**:
- Pause individual window
- Pause all windows globally
- Buffer continues collecting during pause
- Visual indication of paused state
- Resume with single keypress

**Priority**: CORE (moved from Optional)

**Interactive**:
- Press `P` to pause selected window
- Press `p` to pause all windows
- Press `P` or `p` again to resume

---

### UC20: Keyboard Shortcuts and Help

**As Dev the Developer**, I want comprehensive keyboard shortcuts and context-sensitive help so I can work efficiently.

**Acceptance Criteria**:
- F1 for context-sensitive help
- Single-key commands (no Enter needed)
- List all shortcuts with `l` command
- Vim-like navigation where appropriate
- Configurable key bindings

**Priority**: CORE

**Key Commands**:
- `q` - Quit
- `a` - Add window
- `d` - Delete window
- `s` - Swap windows
- `b` - Scrollback
- `/` - Search
- `?` - Highlight pattern
- `e` - Edit filters
- `c` - Change colors
- `F1` - Help

---

## Migration Use Cases

### UC21: Convert Legacy Config

**As Sarah the SysAdmin**, I want to convert my existing multitail.conf to RTAIL's TOML format so I can migrate my workflows.

**Acceptance Criteria**:
- Parse legacy multitail.conf syntax
- Generate equivalent TOML config
- Warn about unsupported features
- Suggest alternatives for deprecated features
- Validation of converted config

**Priority**: IMPORTANT

**Example Command**:
```bash
# Convert legacy config
rtail --convert-config ~/.multitailrc > ~/.config/rtail/config.toml

# Show warnings for deprecated features
rtail --convert-config ~/.multitailrc --verbose
```

---

### UC22: Compatibility Mode

**As Sarah the SysAdmin**, I want RTAIL to read my existing multitail.conf directly so I can try RTAIL without changing my config.

**Acceptance Criteria**:
- Auto-detect legacy config format
- Parse and apply legacy config
- Show warnings for unsupported directives
- Fall back to TOML for ambiguous cases

**Priority**: IMPORTANT

**Example Command**:
```bash
# Use legacy config
rtail --config ~/.multitailrc

# RTAIL auto-detects format and parses accordingly
```

---

## Non-Functional Requirements

### NFR1: Performance

**Requirement**: Handle high-volume log streams without lag or data loss.

**Metrics**:
- Aggregate throughput: 1M lines/second across all sources
- Per-file throughput: 100K lines/second minimum
- UI responsiveness: <16ms frame time (60 FPS)
- Memory footprint: <100MB for typical workload (10 files, 1K lines/file buffered)
- Startup time: <100ms

### NFR2: Reliability

**Requirement**: Never crash or lose data due to unexpected input.

**Criteria**:
- Handle binary data gracefully (display as hex or skip)
- Handle non-UTF8 files (try to decode, fall back to binary mode)
- Handle very long lines (10MB+) without memory issues
- Handle file deletion/recreation during monitoring
- Handle filesystem errors (network fs disconnects, permission changes)
- Graceful degradation on resource limits

### NFR3: Usability

**Requirement**: Easy to learn for multitail users, intuitive for new users.

**Criteria**:
- Command-line interface compatible with common multitail patterns
- Interactive help accessible via F1
- Clear error messages with suggestions
- Sensible defaults (no config required for basic use)
- Progressive disclosure (advanced features don't clutter simple workflows)

### NFR4: Portability

**Requirement**: Work consistently across platforms.

**Platforms**:
- Linux (Ubuntu 20.04+, RHEL 8+, Arch, Debian)
- macOS (11+, both Intel and Apple Silicon)
- Windows (Windows 10+, via WSL or native if feasible)

**Considerations**:
- Use cross-platform file watching (notify crate)
- Handle platform-specific line endings (LF vs CRLF)
- Support various terminal emulators (xterm, kitty, iTerm2, Windows Terminal)

### NFR5: Accessibility

**Requirement**: Usable in various terminal environments.

**Criteria**:
- Work in 80x24 minimum terminal size
- Degrade gracefully in monochrome terminals
- Support screen readers (aria labels where applicable)
- High contrast color schemes available
- Adjustable UI density (compact vs spacious)

## Acceptance Testing Approach

### Test Scenario: Basic Multi-File Monitoring
```bash
# Setup
echo "line 1" > test1.log
echo "line 2" > test2.log

# Execute
rtail test1.log test2.log &
RTAIL_PID=$!

# Stimulus
echo "line 3" >> test1.log
echo "line 4" >> test2.log
sleep 1

# Verify
# - Both windows show their respective files
# - New lines appear in correct windows
# - Status lines show filenames
# - Can switch focus between windows

kill $RTAIL_PID
```

### Test Scenario: Filter and Color
```bash
# Setup
cat > test.log <<EOF
ERROR: critical failure
WARN: something suspicious
INFO: normal operation
DEBUG: detailed trace
EOF

# Execute
rtail -e "ERROR|WARN" --color-scheme syslog test.log

# Verify
# - Only ERROR and WARN lines shown
# - ERROR in red, WARN in yellow
# - Filter count in status (2 matched)
```

### Test Scenario: Scrollback and Search
```bash
# Setup (100 lines)
seq 1 100 > test.log

# Execute RTAIL, then interactively:
# - Press 'b' for scrollback
# - Press 'Home' to go to start
# - Verify line 1 visible
# - Press '/' and type "50"
# - Press Enter
# - Verify line 50 highlighted and centered
```

## Summary

This document defines 22 user stories covering:
- **Core functionality** (12 stories): File monitoring, filtering, coloring, search, scrollback, commands, splits, merging, config, auto-follow
- **Important features** (7 stories): Wildcards, syslog server, diff mode, sessions, stripping, markers, conversion
- **Optional features** (3 stories): Idle detection, output redirection, advanced interactions

Plus 5 non-functional requirements ensuring performance, reliability, usability, portability, and accessibility.

These stories translate directly to:
- **Implementation tasks**: Each story becomes one or more Rust modules/functions
- **Test cases**: Acceptance criteria become integration tests
- **Documentation**: Stories inform user manual and examples

The TDD approach means: write tests for these stories BEFORE implementing features.
