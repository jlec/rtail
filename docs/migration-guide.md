# Multitail to RTAIL Migration Guide

## Welcome

This guide helps existing multitail users transition to RTAIL. RTAIL maintains 85% feature parity with multitail while offering modern architecture, better performance, and improved cross-platform support.

---

## Installation

### Package Managers

**Homebrew** (macOS/Linux):
```bash
brew install rtail
```

**Cargo** (all platforms):
```bash
cargo install rtail
```

**APT** (Debian/Ubuntu):
```bash
curl -fsSL https://rtail.dev/install.sh | sudo bash
sudo apt install rtail
```

**Binary Downloads**:
```bash
# Download for your platform
curl -L https://github.com/yourusername/rtail/releases/latest/download/rtail-$(uname -s)-$(uname -m).tar.gz | tar xz
sudo mv rtail /usr/local/bin/
```

### Verify Installation

```bash
rtail --version
# rtail 0.1.0
```

---

## Quick Start for Multitail Users

### Basic Usage (Unchanged)

```bash
# Monitor single file
multitail /var/log/syslog    # multitail
rtail /var/log/syslog        # rtail (same!)

# Monitor multiple files
multitail /var/log/syslog /var/log/auth.log    # multitail
rtail /var/log/syslog /var/log/auth.log        # rtail (same!)

# With color scheme
multitail -cS syslog /var/log/syslog    # multitail
rtail --color-scheme syslog /var/log/syslog   # rtail
```

### Interactive Commands (Mostly Unchanged)

Most keyboard shortcuts work the same:
- `q` - Quit
- `b` - Scrollback
- `/` - Search
- `p` - Pause
- `a` - Add window
- `d` - Delete window
- `e` - Edit filters

---

## Command-Line Flag Mapping

### File Operations

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-i file` | `file` or `-f file` | Positional args work, or use `-f` |
| `-I file` | `--merge file` | Merge into previous window |
| `-iw file interval` | `--wildcard --interval N file` | Follow wildcard pattern |
| `-f` | `--follow` | Follow filename (not descriptor) |
| `--follow-all` | `--follow-all` | Same |
| `--retry` | `--retry` | Keep trying to open file |
| `-n N` | `--initial-lines N` | Number of initial lines |
| `-m N` | `--buffer-lines N` | Buffer size (lines) |
| `-mb N` | `--buffer-bytes N` | Buffer size (bytes) |

### Command Execution

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-l command` | `-c command` or `--command` | Execute command |
| `-L command` | `--command --merge` | Execute and merge |
| `-r N` | `--restart N` | Restart interval (seconds) |
| `-R N` | `--diff --restart N` | Diff mode |
| `-rc N / -Rc N` | `--restart N --clear` | Clear on restart |

### Filtering

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-e regex` | `--filter regex` | Show only matching |
| `-E regex` | `--filter-all regex` | Apply to all files |
| `-ev regex` | `--exclude regex` | Hide matching |
| `-ec regex` | `--highlight regex` | Highlight (no filter) |
| `-fr scheme` | `--filter-scheme scheme` | Use predefined filters |
| `-ke regex` | `--strip-regex regex` | Strip by regex |
| `-kr X Y` | `--strip-range X-Y` | Strip character range |
| `-kc delim col` | `--strip-column delim col` | Strip column |

### Color Schemes

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-c` | `--colorize` | Colorize (auto-detect) |
| `-C` | `--colorize-all` | Colorize all files |
| `-cs` | `--color-scheme syslog` | Use syslog scheme |
| `-Cs` | `--color-scheme-all syslog` | Apply to all |
| `-cS scheme` | `--color-scheme scheme` | Use specific scheme |
| `-CS scheme` | `--color-scheme-all scheme` | Apply scheme to all |
| `-ci color` | `--color color` | Use specific color |
| `-cf delim field` | `--color-field delim field` | Color by field |
| `-cT term` | `--terminal-emulation term` | Interpret ANSI codes |

### Display Layout

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-s N` | `--columns N` | Vertical split (N columns) |
| `-sw X,Y,Z` | `--column-widths X,Y,Z` | Column widths |
| `-sn X,Y,Z` | `--windows-per-column X,Y,Z` | Windows per column |
| `-v` | `--vertical-split` | Toggle vertical split |
| `-wh N` | `--window-height N` | Set window height |
| `-d` | `--no-status-update` | Don't update status |
| `-D` | `--no-status` | Don't show status line |
| `-du` | `--status-above` | Status above data |

### Buffer Management

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-m N` | `--buffer-lines N` | Max lines to buffer |
| `-M N` | `--buffer-lines-all N` | Apply to all files |
| `-mb N` | `--buffer-bytes N` | Max bytes to buffer |
| `-bw a/f` | `--buffer-mode all/filtered` | Buffer all or filtered |

### Network

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `--listen [ip]:port` | `--syslog-udp [ip]:port` | Syslog server (UDP) |
| N/A | `--syslog-tcp [ip]:port` | Syslog server (TCP) |

### Miscellaneous

| Multitail | RTAIL | Notes |
|-----------|-------|-------|
| `-F file` | `--config file` | Config file path |
| `-o param` | N/A | Use TOML config instead |
| `-V` | `--version` | Show version |
| `-h` | `--help` | Show help |
| `-t title` | `--title title` | Window title |
| `-ts` | `--timestamp` | Add timestamp to lines |
| `-b N` | `--tab-width N` | TAB width |
| `--basename` | `--basename` | Show only filename |
| `--label text` | `--label text` | Prefix each line |

---

## Configuration Migration

### multitail.conf → rtail.toml

RTAIL uses TOML format for configuration but can also read legacy multitail.conf files.

#### Option 1: Automatic Conversion

```bash
# Convert your existing config
rtail --convert-config ~/.multitailrc > ~/.config/rtail/config.toml

# Review the generated TOML
cat ~/.config/rtail/config.toml

# Use the new config
rtail --config ~/.config/rtail/config.toml
```

#### Option 2: Compatibility Mode

```bash
# RTAIL auto-detects and parses legacy format
rtail --config ~/.multitailrc

# Warnings shown for unsupported directives
```

### Configuration Examples

**Before (multitail.conf)**:
```
# Color scheme definition
colorscheme:syslog
cs_re:^.* ERROR.*:red,black,bold
cs_re:^.* WARN.*:yellow,black
scheme:syslog:^/var/log/syslog$

# Settings
check_mail:60
tab_stop:8
```

**After (rtail.toml)**:
```toml
[global]
tab_width = 8

[color_scheme.syslog]
[[color_scheme.syslog.patterns]]
pattern = "^.* ERROR.*"
match_type = "full_line"
foreground = "red"
background = "black"
bold = true

[[color_scheme.syslog.patterns]]
pattern = "^.* WARN.*"
match_type = "full_line"
foreground = "yellow"
background = "black"

[color_scheme_mapping]
"^/var/log/syslog$" = "syslog"
```

### Source Configuration

**Before (multitail.conf)**:
```
# Not typically in config, specified via CLI
```

**After (rtail.toml)**:
```toml
[[source]]
type = "file"
path = "/var/log/syslog"
follow = true
initial_lines = 10
buffer_lines = 2000
color_scheme = "syslog"

[source.filters]
include = ["ERROR|WARN"]
exclude = ["DEBUG"]

[[source]]
type = "command"
command = "docker logs -f myapp"
restart_on_exit = true
restart_interval = "5s"
```

---

## Behavioral Differences

### Intentional Changes

#### 1. File Watching

**Multitail**: Spawns `tail -f` subprocess for each file

**RTAIL**: Uses native file watching (inotify/kqueue/FSEvents)

**Impact**: Slightly different behavior on some edge cases (network filesystems, rapid rotation). RTAIL is generally more efficient but may need polling fallback on some network FS.

**Workaround**: Use `--poll` flag to force polling mode.

---

#### 2. Error Handling

**Multitail**: Fatal errors exit the entire program

**RTAIL**: Graceful degradation per-window, errors shown in UI

**Impact**: Individual file failures don't crash RTAIL. Users can retry or dismiss errors.

**Example**:
```
Multitail: Permission denied on /var/log/secure → exits
RTAIL: Permission denied on /var/log/secure → shows error in window, other windows continue
```

---

#### 3. Configuration Format

**Multitail**: Custom line-based format (colorscheme:, cs_re:, etc.)

**RTAIL**: TOML (with legacy compatibility)

**Impact**: Native TOML format is more structured and validatable. Legacy format still supported via compatibility layer.

---

### Minor Differences

| Behavior | Multitail | RTAIL |
|----------|-----------|-------|
| Color pair limits | Limited by ncurses (64-256) | Unlimited (24-bit color) |
| Default buffer size | 100 lines | 1000 lines |
| Startup time | ~50-100ms | <100ms (target) |
| Memory usage | ~10-20MB typical | <100MB typical |
| Max file descriptors | ~1024 (select limit) | Unlimited (tokio) |
| Regex engine | POSIX regex | Rust regex crate (slightly different syntax) |

---

## Deprecated Features

RTAIL intentionally excludes 15% of multitail features that are obsolete or better handled by modern alternatives.

### Features NOT in RTAIL

| Feature | Multitail Flag | Alternative |
|---------|----------------|-------------|
| Remote file monitoring | N/A | Use `ssh user@host rtail file.log` or log aggregators (Loki, Elasticsearch) |
| Mail notification | `check_mail:N` | Use dedicated email client notifications |
| Xterm title manipulation | `-x title` | Modern terminals auto-set titles |
| Clipboard integration | `x` in scrollback | Use terminal emulator's built-in selection copy |
| Conversion schemes | `-cv scheme` | Preprocess logs with `jq`, `dateconv`, `dig`, etc. |
| Edit schemes | `editscheme:` | Preprocess with `sed`, `awk`, custom scripts |
| Bind external commands | `bind:key:cmd` | Use terminal multiplexer shortcuts or scripts |
| Shell configuration | `shell:path` | Uses system default $SHELL |
| Redirect to syslog | `-Ua/-Uf` | Use dedicated log forwarders (rsyslog, syslog-ng, fluent-bit) |
| Terminal mode | `k` key | Use proper terminal or tmux |
| RGB color editing | `C` interactive | Edit colors in config file using hex/RGB values |

### Migration Strategies

#### Remote File Monitoring

**Old multitail approach**: Built-in SSH support

**RTAIL approach**:
```bash
# Option 1: SSH directly
ssh user@server "rtail /var/log/app.log"

# Option 2: Use log aggregation
# Configure app to send logs to central system
# Monitor centrally with RTAIL
```

---

#### Conversion Schemes (IP→hostname, epoch→date)

**Old multitail approach**: Built-in conversion schemes

**RTAIL approach**: Preprocess logs
```bash
# IP to hostname
tail -f /var/log/access.log | \
    sed -E 's/([0-9]+\.[0-9]+\.[0-9]+\.[0-9]+)/$(dig +short -x \1)/g' | \
    rtail

# Epoch to date
tail -f /var/log/app.log | \
    perl -pe 's/(\d{10})/localtime($1)/ge' | \
    rtail

# Or use modern log tools
jq -r '.timestamp |= (. | tonumber | todateiso8601)' log.json | rtail
```

---

#### Clipboard Integration

**Old multitail approach**: Built-in xclip/pbcopy support

**RTAIL approach**: Use terminal emulator
```
# Modern terminal emulators support selection copy
# iTerm2, kitty, Windows Terminal, GNOME Terminal, etc.
1. Select text with mouse
2. Copy with Cmd+C (Mac) or Ctrl+Shift+C (Linux)

# Or pipe through clipboard tool
rtail --filter "ERROR" /var/log/app.log | tee >(pbcopy)  # macOS
rtail --filter "ERROR" /var/log/app.log | tee >(xclip -selection clipboard)  # Linux
```

---

## Common Workflows Translated

### Workflow 1: Monitor System Logs

**Multitail**:
```bash
multitail -cS syslog /var/log/syslog -cS syslog /var/log/auth.log -cS apache /var/log/apache2/error.log
```

**RTAIL**:
```bash
rtail --color-scheme syslog /var/log/syslog /var/log/auth.log --color-scheme apache /var/log/apache2/error.log
```

---

### Workflow 2: Filter for Errors Across Multiple Logs

**Multitail**:
```bash
multitail -E "ERROR|FATAL" /var/log/app1.log /var/log/app2.log /var/log/app3.log
```

**RTAIL**:
```bash
rtail --filter-all "ERROR|FATAL" /var/log/app1.log /var/log/app2.log /var/log/app3.log

# Or with config:
cat > rtail.toml <<EOF
[[source]]
type = "file"
path = "/var/log/app1.log"
filters = ["ERROR|FATAL"]

[[source]]
type = "file"
path = "/var/log/app2.log"
filters = ["ERROR|FATAL"]

[[source]]
type = "file"
path = "/var/log/app3.log"
filters = ["ERROR|FATAL"]
EOF

rtail --config rtail.toml
```

---

### Workflow 3: Monitor Commands with Diff

**Multitail**:
```bash
multitail -R 5 -l "docker ps -a" -R 5 -l "kubectl get pods"
```

**RTAIL**:
```bash
rtail --command "docker ps -a" --diff --restart 5 --command "kubectl get pods" --diff --restart 5
```

---

### Workflow 4: Vertical Split for Service Groups

**Multitail**:
```bash
multitail -s 2 /var/log/nginx/access.log /var/log/nginx/error.log /var/log/app/app.log /var/log/app/error.log
```

**RTAIL**:
```bash
rtail --columns 2 \
    /var/log/nginx/access.log /var/log/nginx/error.log \
    --next-column \
    /var/log/app/app.log /var/log/app/error.log
```

---

### Workflow 5: Merge and Search

**Multitail**:
```bash
multitail -cS syslog -I /var/log/syslog -I /var/log/auth.log -I /var/log/kern.log
# Then press '/' to search
```

**RTAIL**:
```bash
rtail --merge --color-scheme syslog /var/log/syslog /var/log/auth.log /var/log/kern.log
# Press '/' to search (same!)
```

---

## Troubleshooting

### Issue: Config file not found

**Error**: `Config file not found: ~/.multitailrc`

**Solution**:
```bash
# RTAIL looks for config in different location by default
mkdir -p ~/.config/rtail
rtail --convert-config ~/.multitailrc > ~/.config/rtail/config.toml

# Or specify explicitly
rtail --config ~/.multitailrc  # RTAIL can read legacy format
```

---

### Issue: Regex doesn't match expected lines

**Error**: Pattern works in multitail but not RTAIL

**Solution**: RTAIL uses Rust regex syntax (similar to PCRE), not POSIX regex.

**Common differences**:
```
Multitail (POSIX):    [:alpha:]
RTAIL (Rust regex):   [a-zA-Z]

Multitail:    \<word\>
RTAIL:        \bword\b

Multitail:    {,5}  (0 to 5)
RTAIL:        {0,5}
```

**Fix**: Update regex patterns for Rust regex syntax. See https://docs.rs/regex/latest/regex/#syntax

---

### Issue: File on network FS not updating

**Error**: File watched but new lines not appearing

**Solution**: Network filesystems may not support inotify/FSEvents.

```bash
# Force polling mode
rtail --poll --poll-interval 1000  # Check every 1 second
```

---

### Issue: Colors different than multitail

**Error**: Colors don't match exactly

**Solution**: RTAIL supports 24-bit color (truecolor) while multitail is limited to 256 colors.

```bash
# Use 256-color mode for compatibility
rtail --color-mode 256 /var/log/syslog

# Or adjust colors in config
```

---

### Issue: "Command not found: tail"

**Error**: RTAIL expects external `tail` command

**Solution**: RTAIL doesn't spawn tail; it watches files directly.

This error should not occur in RTAIL. If you see it, verify you're running RTAIL, not multitail:

```bash
which rtail
rtail --version
```

---

### Issue: Missing feature

**Error**: Feature from multitail not available

**Solution**: Check if feature was intentionally excluded (see "Deprecated Features" above).

If feature is needed:
1. Check if alternative approach exists
2. File feature request: https://github.com/yourusername/rtail/issues
3. Consider contributing: https://github.com/yourusername/rtail/blob/main/CONTRIBUTING.md

---

## Getting Help

### Resources

- **Documentation**: https://rtail.dev/docs
- **GitHub**: https://github.com/yourusername/rtail
- **Issues**: https://github.com/yourusername/rtail/issues
- **Discussions**: https://github.com/yourusername/rtail/discussions

### Community

- **Discord**: https://discord.gg/rtail (for real-time help)
- **Reddit**: r/rtail
- **Stack Overflow**: Tag `rtail`

### Reporting Bugs

When reporting issues, include:
- RTAIL version (`rtail --version`)
- Operating system and version
- Full command or config used
- Expected vs actual behavior
- Error messages (if any)

---

## Contributing

RTAIL is open source! Contributions welcome:

- **Bug reports**: https://github.com/yourusername/rtail/issues
- **Feature requests**: https://github.com/yourusername/rtail/discussions
- **Pull requests**: https://github.com/yourusername/rtail/pulls
- **Documentation**: https://github.com/yourusername/rtail/tree/main/docs

---

## Appendix: Complete Flag Comparison

[See separate comprehensive flag mapping table at: https://rtail.dev/migration/flags]

---

## Feedback

This migration guide is a living document. If you find issues or have suggestions:

- **Edit on GitHub**: https://github.com/yourusername/rtail/edit/main/docs/migration-guide.md
- **File an issue**: https://github.com/yourusername/rtail/issues/new?template=docs

Thank you for trying RTAIL!
