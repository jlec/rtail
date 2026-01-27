# RTAIL Feature Triage

## Purpose

This document systematically reviews all multitail features to determine which should be included in RTAIL. The goal is to maintain the core value proposition while removing obsolete, legacy, or hard-to-maintain features that don't align with modern tool ecosystems.

## Triage Methodology

Features are classified into five priority levels:

- **CORE**: Essential features that define the tool's purpose
- **IMPORTANT**: Valuable features used by many users
- **OPTIONAL**: Nice-to-have features that enhance usability
- **LEGACY**: Features superseded by better modern approaches
- **OBSOLETE**: Features no longer relevant or used

## Feature Inventory by Category

### 1. File Operations

#### CORE Features ✅
- **Basic tailing** (`-i file`): Monitor single file
- **Follow mode** (`-f`, `--follow-all`): Handle log rotation (follow filename not descriptor)
- **Multiple files**: Monitor multiple files simultaneously
- **Merge files** (`-I`): Combine multiple sources into one window
- **Initial lines** (`-n`, `-N`): Control how many lines to tail initially
- **Retry on failure** (`--retry`, `--retry-all`): Keep trying to open inaccessible files

#### IMPORTANT Features ⚠️
- **Wildcard monitoring** (`-iw`): Automatically switch to newest matching file
- **Directory watching** (`-q`, `-Q`): Monitor directory for new files

#### LEGACY Features ⛔
- **Remote file monitoring via SSH**: Better handled by modern tools like `ssh user@host multitail` or log aggregation systems (Elasticsearch, Loki, etc.)
  - **Rationale**: Adds SSH client dependency, complex error handling, better to use native SSH or modern log aggregators
  - **Impact**: Users can still use `ssh user@host rtail file.log` for simple cases

### 2. Command Execution

#### CORE Features ✅
- **Execute command** (`-l`): Run command and monitor output
- **Merge command output** (`-L`): Combine command into existing window
- **Restart on exit** (`-r`, `-R`): Restart command when it terminates
- **Diff mode** (`-R`): Show only changes between command runs
- **Clear on restart** (`-rc`, `-Rc`): Clear window before restarting

#### OPTIONAL Features 💡
- **Process signals** (interactive): Send signals to running processes

### 3. Display and Windows

#### CORE Features ✅
- **Multiple windows**: Display multiple log sources in separate windows
- **Vertical splits** (`-s`, `-v`): Split screen into columns
- **Window layouts** (`-sw`, `-sn`): Configure column widths and window counts
- **Status lines** (`-d`, `-D`, `-du`): Show/hide status information
- **Window management**: Add, delete, swap, hide/unhide windows interactively
- **Scrollback** (`-m`, `-mb`): Buffered history with configurable limits
- **Scrollback mode** (`b`, `B`): Interactive scrollback viewer
- **Auto-scroll**: Follow tail behavior (pause/resume)

#### IMPORTANT Features ⚠️
- **Window sizing** (`-wh`, `-j`): Set window heights
- **Full-screen scrollback** (F9): Maximize scrollback view
- **Window focus**: Navigate between windows with keyboard

#### OPTIONAL Features 💡
- **Screen dump** (`g`): Save screen contents to file
- **Statistics display** (`t`, `i`): Show line counts, rates, timing info

#### LEGACY Features ⛔
- **Mail notification** (`check_mail`): Check for new mail and show visual indicator
  - **Rationale**: Email clients have their own notifications, terminal tools shouldn't mix concerns
  - **Impact**: Minimal - users rely on dedicated email notification systems

- **Xterm title bar manipulation** (`-x`, `titlebar`): Set terminal window title
  - **Rationale**: Modern terminal emulators handle this better via OSC sequences; application shouldn't control terminal chrome
  - **Impact**: Low - modern terminals auto-set titles; users who need this can use terminal-specific features

### 4. Filtering and Search

#### CORE Features ✅
- **Regex filtering** (`-e`, `-E`): Show only matching lines
- **Inverse filtering** (`-ev`): Hide matching lines
- **Highlight matches** (`-ec`, `-eC`): Color matching patterns
- **Multiple filters**: Stack multiple regex filters
- **Interactive filter editing** (`e`, `f`): Add/edit/delete filters at runtime
- **Global search** (`/`): Search across all windows
- **Highlight pattern** (`?`): Highlight pattern in all windows
- **Case sensitivity toggle** (`I`): Case-sensitive/insensitive search
- **Search in scrollback**: Search within buffered history

#### IMPORTANT Features ⚠️
- **Filter schemes** (`-fr`): Predefined filter sets from config
- **Strip parts** (`-ke`, `-kr`, `-kc`, `-ks`): Remove portions of lines (regex, range, column, schemes)
- **Show substrings** (`-kS`): Keep only regex matches
- **Search history**: Remember previous searches

#### OPTIONAL Features 💡
- **Execute on match** (`-ex`, `-eX`): Run external command when pattern matches
- **Beep on match** (`--beep-interval`, `--bi`): Audio notification for matches
- **No repeat** (`--no-repeat`): Suppress "last message repeated N times"

### 5. Coloring and Formatting

#### CORE Features ✅
- **Color schemes** (`-c`, `-C`, `-cs`, `-Cs`, `-cS`, `-CS`): Apply predefined color schemes
- **50+ predefined schemes**: syslog, apache, ssh, oracle, weblogic, etc.
- **Regex-based coloring** (`cs_re`, `cs_re_s`): Color lines by pattern
- **Conditional coloring** (`cs_re_val_*`): Color based on value comparisons
- **Color by field** (`-cf`, `-Cf`): Colorize specific delimited fields
- **Attribute support**: Bold, underline, reverse, blink, dim
- **256-color support**: Full color palette
- **Interactive color editing** (`c`, `C`): Modify colors at runtime

#### IMPORTANT Features ⚠️
- **Terminal emulation** (`-cT`): Interpret ANSI/VT100 escape codes in input
- **Scheme auto-selection** (`scheme:name:regex`): Auto-apply scheme by filename pattern
- **Alternating line colors**: Visual separation (if supported)

#### LEGACY Features ⛔
- **RGB color editing** (`C` interactive): Edit RGB components of colors
  - **Rationale**: Terminal color capabilities vary widely; better to use predefined schemes or hex colors in config
  - **Impact**: Low - predefined schemes cover most needs; advanced users can edit config files

- **Default colors support**: Use terminal's default fg/bg colors
  - **Rationale**: Modern TUI libraries (ratatui) handle this automatically; explicit control unnecessary
  - **Impact**: Minimal - default behavior works for most terminals

### 6. Configuration

#### CORE Features ✅
- **Config file**: TOML-based configuration (native)
- **CLI overrides**: Command-line options override config
- **Color scheme definitions**: Define custom schemes
- **Filter scheme definitions**: Reusable filter sets
- **Key bindings**: Configurable keyboard shortcuts

#### IMPORTANT Features ⚠️
- **Legacy config parser**: Read multitail.conf format
- **Config conversion tool**: `rtail --convert-config` to migrate
- **Include files** (`include:`): Modular config files
- **Per-file settings**: Apply settings to specific files/patterns

#### OPTIONAL Features 💡
- **Config reload**: Reload config without restarting (if feasible)

#### LEGACY Features ⛔
- **Bind external commands** (`bind:key:program`): Execute shell commands on keypress
  - **Rationale**: Security risk (arbitrary command execution), complex to implement safely, rarely used
  - **Impact**: Low - power users can use terminal multiplexer shortcuts or external scripts

- **Shell configuration** (`shell:`): Specify shell for commands
  - **Rationale**: Use system default shell ($SHELL) or explicit command invocation; no need for config option
  - **Impact**: Minimal - default behavior works for 99% of cases

### 7. Network Features

#### IMPORTANT Features ⚠️
- **Syslog server** (`--listen`): Act as syslog receiver (TCP/UDP)
- **RFC 3164 support**: BSD syslog format parsing
- **RFC 5424 support**: New syslog format parsing

#### OPTIONAL Features 💡
- **TLS support**: Encrypted syslog transmission (if demand exists)

#### LEGACY Features ⛔
- **Redirect to syslog** (`-Ua`, `-Uf`): Send output to remote syslog servers
  - **Rationale**: Better handled by dedicated log forwarding tools (rsyslog, syslog-ng, fluent-bit)
  - **Impact**: Medium - users monitoring logs shouldn't also be routing logs; separate concerns

### 8. Buffer and Data Management

#### CORE Features ✅
- **Circular buffer**: Bounded memory with configurable limits (lines/bytes)
- **Dual limits**: Control by line count OR byte size
- **Buffer clearing** (`n`, `N`): Clear individual or all buffers
- **Save buffer** (`s` in scrollback): Save to file
- **Dropped line statistics**: Track buffer overruns

#### IMPORTANT Features ⚠️
- **Buffer policy** (`-bw`): Store all lines or only filtered lines

#### OPTIONAL Features 💡
- **Buffer size status**: Visual indication of buffer fullness

### 9. Advanced/Interactive Features

#### CORE Features ✅
- **Interactive help** (F1): Context-sensitive help system
- **Key binding list** (`l`): Show all keyboard shortcuts
- **Pause/unpause** (`p`, `P`): Freeze/resume log tailing
- **Line wrap modes** (`-p`, `-P`, `y`): Various wrap strategies (left, all, right, syslog, offset, word)
- **Horizontal scrolling**: View long lines (when wrap disabled)

#### IMPORTANT Features ⚠️
- **Session scripts** (`w`): Generate script to recreate current session
- **Window idle detection** (`--closeidle`): Auto-close inactive windows

#### OPTIONAL Features 💡
- **Heartbeat** (`-H`): Visual keepalive indicator
- **Tab width** (`-b`, `tab_stop`): Configure TAB expansion
- **Basename mode** (`--basename`): Show only filename, not full path
- **Label prefix** (`--label`): Prepend text to each line
- **Subwindow ID display** (`-S`, Ctrl+T): Show source markers in merged windows
- **Marker lines** (`0-9`, `--mark-interval`, `--mark-change`): Insert visual separators

#### LEGACY Features ⛔
- **Conversion schemes** (`-cv`, `conversion:`): IP→hostname, epoch→date, TAI64N, hex→dec, errno→string
  - **Rationale**: Modern log tools handle this better (jq, gron, log parsers); adds DNS lookups (slow), timestamp parsing complexity
  - **Impact**: Medium - power feature but rarely used; users can preprocess logs with specialized tools

- **Edit schemes** (`editscheme:`): Line modification pipelines
  - **Rationale**: Complex, rarely used; better handled by log preprocessing (sed, awk, jq)
  - **Impact**: Low - niche feature with better alternatives

- **Clipboard integration** (`x` in scrollback): Copy buffer to system clipboard (xclip/pbcopy)
  - **Rationale**: Modern terminals have built-in selection copy; platform-specific dependencies (X11, macOS)
  - **Impact**: Low - terminal emulator selection is more universal and doesn't require X11/platform libs

- **Terminal mode** (`k`): Limited interactive terminal for commands
  - **Rationale**: Complex, limited functionality; users should use proper terminal or tmux
  - **Impact**: Low - niche feature with confusing UX

### 10. Output Redirection

#### IMPORTANT Features ⚠️
- **Tee to file** (`-a`, `-A`): Write output to file (filtered/unfiltered)
- **Pipe to command** (`-g`, `-G`): Send output to external program

#### LEGACY Features ⛔
- **Redirect to syslog** (see Network Features above)

### 11. File and Process Management

#### CORE Features ✅
- **Restart windows** (`R`): Restart individual file/command monitor
- **Close windows** (`d`): Remove window
- **Truncate logfiles** (`T`): Truncate file to zero (with confirmation)

#### IMPORTANT Features ⚠️
- **Wipe window** (`o`, `O`): Clear display without clearing buffer
- **Process signals** (`Y`): Send signal to monitored process

#### OPTIONAL Features 💡
- **Hide "window closed" popups** (`-z`): Suppress close notifications

### 12. Timestamps and Metadata

#### IMPORTANT Features ⚠️
- **Add timestamps** (`-ts`): Prepend timestamp to each line
- **Timestamp format** (`ts_format`): strftime-based format string
- **Markerline timestamps** (`-T`): Add time to marker lines

#### OPTIONAL Features 💡
- **Abbreviate filesize** (`abbreviate_filesize`): Show KB/MB/GB in stats

## Summary Statistics

### Inclusion Counts by Priority

- **CORE**: ~60 features (essential functionality)
- **IMPORTANT**: ~30 features (valuable additions)
- **OPTIONAL**: ~20 features (nice-to-have)
- **LEGACY**: ~15 features (excluded - modern alternatives exist)
- **OBSOLETE**: ~5 features (excluded - no longer relevant)

**Total from original multitail**: ~130 distinct feature areas
**Included in RTAIL**: ~110 features (85% of original)
**Excluded**: ~20 features (15% of original)

### Key Exclusions and Rationale

1. **Remote file monitoring via SSH**: Use native SSH or log aggregation systems
2. **Mail notification**: Email clients handle this
3. **Xterm title manipulation**: Modern terminals auto-set titles
4. **RGB color editing**: Config-based hex colors sufficient
5. **Bind external commands**: Security risk, complex, rarely used
6. **Shell configuration**: Use system defaults
7. **Redirect to syslog**: Dedicated log forwarding tools better
8. **Conversion schemes**: Modern log tools (jq, etc.) handle this
9. **Edit schemes**: Preprocessing tools (sed, awk) better suited
10. **Clipboard integration**: Terminal emulators handle selection copy
11. **Terminal mode**: Proper terminals or tmux better
12. **Default colors support**: TUI library handles automatically

### Impact Assessment

- **High-impact exclusions**: None - all excluded features have better modern alternatives
- **Medium-impact exclusions**:
  - Remote file monitoring (use log aggregators or `ssh host rtail`)
  - Conversion schemes (use jq or other preprocessing)
  - Redirect to syslog (use rsyslog/syslog-ng)
- **Low-impact exclusions**: All others (niche features, better alternatives exist)

## Implementation Priority

### Phase 1 (MVP): Core Features Only
Focus on getting essential functionality working with TDD approach:
- File tailing, rotation handling
- Multiple windows, vertical splits, scrollback
- Basic filtering and regex
- Color schemes (top 10-20 most used)
- Interactive window management

### Phase 2: Important Features
Add valuable features after core is stable:
- Wildcard monitoring, directory watching
- Syslog server mode
- Full color scheme library (50+ schemes)
- Advanced filtering (strips, schemes)
- Command execution with diff mode

### Phase 3: Optional Features
Nice-to-have features if time permits:
- Session scripts
- Window idle detection
- Heartbeat, markers
- Process signals
- Output redirection (tee, pipe)

### Not Implemented: Legacy Features
Explicitly excluded - document in migration guide as intentional omissions with alternatives.

## Migration Guide Notes

The migration guide should clearly document:
1. **Excluded features with alternatives**:
   - "multitail's SSH monitoring → Use `ssh user@host rtail` or log aggregators like Loki"
   - "multitail's conversion schemes → Preprocess logs with `jq`, `dateconv`, or similar"
   - "multitail's clipboard copy → Use terminal emulator's built-in selection copy"

2. **Behavioral changes**:
   - Native file watching (notify crate) vs spawned tail processes
   - Async architecture vs single-threaded select()
   - TOML config (recommended) vs legacy multitail.conf (supported via compatibility layer)

3. **Feature parity commitment**:
   - 85% of original features supported
   - All core use cases maintained
   - Modern architecture with better performance

## Conclusion

RTAIL maintains multitail's core value proposition (powerful multi-file log monitoring) while removing 15% of features that:
- Have better modern alternatives (log aggregators, terminal features, preprocessing tools)
- Add complexity without corresponding value (rarely used features)
- Create maintenance burden (platform-specific code, security risks)

The result is a cleaner, more maintainable codebase that delivers the essential multitail experience with modern Rust benefits (safety, performance, async I/O, better error handling).
