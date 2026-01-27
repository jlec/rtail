# RTAIL Architecture Design

## Executive Summary

RTAIL is a modern Rust rewrite of multitail that maintains feature parity (85% of original features) while leveraging contemporary architectural patterns. The design uses **async/await** (tokio), modern **TUI framework** (ratatui), efficient **file watching** (notify crate), and **TOML configuration** with backward compatibility for multitail.conf.

**Key Improvements over Multitail**:
- Async I/O for better performance and scalability
- Cross-platform without #ifdef blocks
- Graceful error handling (no fatal crashes)
- Test-Driven Development approach
- Modern Rust safety guarantees

---

## 1. Core Architectural Philosophy

### 1.1 Design Principles

**1. Async-First Architecture**

Unlike multitail's `select()`-based event loop, RTAIL embraces tokio's async runtime:
- Non-blocking file I/O with tokio::fs
- Concurrent file monitoring (one task per file)
- Responsive TUI rendering
- Clean cancellation semantics via drop
- Better CPU utilization across cores

**2. Separation of Concerns**

Three-layer architecture with clear boundaries:

```
┌─────────────────────────────────────────┐
│         Presentation Layer               │
│  (TUI rendering, user input handling)    │
│         - ratatui widgets                │
│         - crossterm events               │
└─────────────────────────────────────────┘
                  ↕
┌─────────────────────────────────────────┐
│         Business Logic Layer             │
│  (filtering, coloring, window mgmt)      │
│         - Filter pipeline                │
│         - Color schemes                  │
│         - Window layout                  │
└─────────────────────────────────────────┘
                  ↕
┌─────────────────────────────────────────┐
│           Data Layer                     │
│  (file watching, buffering, ingestion)   │
│         - notify file watcher            │
│         - Circular buffers               │
│         - Line sources (files/commands)  │
└─────────────────────────────────────────┘
```

**3. Error Recovery**

Unlike multitail's fatal error model, RTAIL uses `Result<T, E>` types with graceful degradation:
- Individual file failures don't crash the application
- Transient errors (network FS disconnects) are retried
- Errors shown in UI with user action options (retry/dismiss)
- Resource exhaustion handled gracefully

**4. Test-Driven Development**

TDD as the primary development paradigm:
- Write tests BEFORE implementing features
- Red-Green-Refactor cycle for each feature
- Property-based testing for complex behaviors (buffers, filters)
- Integration tests define acceptance criteria
- Continuous Integration runs full test suite

---

### 1.2 Concurrency Model

```
Tokio Runtime (Multi-threaded work-stealing scheduler)
│
├── TUI Event Loop (single task, owns terminal)
│   ├── Render loop (60 FPS cap)
│   └── Input handler (keyboard, mouse, resize)
│
├── File Watcher Pool (one task per file source)
│   ├── File Watcher 1 → Filter → Buffer Channel
│   ├── File Watcher 2 → Filter → Buffer Channel
│   └── File Watcher N → Filter → Buffer Channel
│
├── Command Monitor Pool (one task per command)
│   ├── Command 1 (stdin/stdout) → Filter → Buffer Channel
│   └── Command N → Filter → Buffer Channel
│
├── Buffer Manager (single task, coordinates writes)
│   └── Aggregates lines from all sources
│
└── Syslog Server (optional, network mode)
    ├── TCP Listener (spawns per-connection tasks)
    └── UDP Socket (inline processing)
```

**Key Design Decisions**:
- **Single TUI task**: Prevents race conditions on terminal state
- **Per-file tasks**: Isolated failure domains, independent lifecycle
- **Channel-based communication**: tokio::sync::mpsc for backpressure
- **Shared state**: Arc<RwLock<T>> for read-heavy structures (config, color schemes)
- **Message passing**: Preferred over shared memory for coordination

---

## 2. Module Structure

### 2.1 Workspace Layout

```
rtail/
├── Cargo.toml                  # Workspace root
├── README.md
├── LICENSE
├── docs/                       # Documentation (this folder)
├── crates/                     # All Rust crates
│   ├── rtail/                  # Main binary crate
│   ├── rtail-core/             # Core types and traits
│   ├── rtail-watch/            # File watching abstraction
│   ├── rtail-buffer/           # Circular buffer implementation
│   ├── rtail-filter/           # Regex filtering and coloring
│   ├── rtail-config/           # Configuration parsing (TOML + legacy)
│   ├── rtail-tui/              # TUI components and rendering
│   └── rtail-syslog/           # Syslog server mode (optional)
├── tests/                      # Integration tests
│   ├── integration/            # End-to-end functional tests
│   └── compat/                 # Multitail compatibility tests
├── benches/                    # Performance benchmarks (Criterion)
└── examples/                   # Usage examples
```

### 2.2 Crate Dependency Graph

```
rtail (binary)
  │
  ├──> rtail-tui (UI layer)
  │      └──> rtail-core
  │
  ├──> rtail-watch (file monitoring)
  │      └──> rtail-core
  │
  ├──> rtail-buffer (data storage)
  │      └──> rtail-core
  │
  ├──> rtail-filter (regex processing)
  │      └──> rtail-core
  │
  ├──> rtail-config (configuration)
  │      └──> rtail-core
  │
  └──> rtail-syslog (network mode, optional)
         └──> rtail-core

rtail-core (foundation)
  └──> (no internal dependencies)
```

**Rationale**: `rtail-core` contains shared types and traits that all other crates depend on. This ensures a single source of truth for core abstractions.

---

## 3. Detailed Module Designs

### 3.1 rtail-core: Foundation Types and Traits

**Purpose**: Define core types, traits, and interfaces used across all crates.

**Key Types**:

```rust
/// Unique identifier for log sources
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceId(u32);

/// A single log line with metadata
pub struct LogLine {
    /// When the line was received
    pub timestamp: SystemTime,

    /// Which source produced this line
    pub source_id: SourceId,

    /// Line content (zero-copy when possible)
    pub content: Cow<'static, str>,

    /// Raw bytes (for non-UTF8 lines)
    pub raw_bytes: Option<Vec<u8>>,
}

/// Metadata about a log source
pub struct SourceMetadata {
    pub name: String,
    pub source_type: SourceType,
    pub created_at: SystemTime,
}

pub enum SourceType {
    File { path: PathBuf, follow: bool },
    Command { command: String, args: Vec<String> },
    Syslog { protocol: Protocol, address: SocketAddr },
    Stdin,
}

/// Core trait for anything that produces log lines
#[async_trait]
pub trait LineSource: Send {
    /// Fetch the next line (returns None on EOF/close)
    async fn next_line(&mut self) -> Result<Option<LogLine>, SourceError>;

    /// Unique identifier for this source
    fn source_id(&self) -> SourceId;

    /// Metadata about this source
    fn metadata(&self) -> &SourceMetadata;

    /// Pause line production (buffering continues)
    async fn pause(&mut self) -> Result<(), SourceError>;

    /// Resume line production
    async fn resume(&mut self) -> Result<(), SourceError>;
}

/// Errors that can occur in line sources
#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("File not found: {path}")]
    FileNotFound { path: PathBuf },

    #[error("Permission denied: {path}")]
    PermissionDenied { path: PathBuf },

    #[error("Command failed: {code}")]
    CommandFailed { code: i32 },
}
```

**Design Rationale**:
- **Cow<'static, str>**: Zero-copy when lines don't need transformation
- **SystemTime**: Standard Rust timestamp type, portable
- **SourceId**: Cheap to copy, efficient HashMap key
- **async_trait**: Async trait methods for LineSource
- **thiserror**: Rich error types with helpful messages

---

### 3.2 rtail-watch: File Monitoring

**Purpose**: Provide cross-platform file watching with rotation detection.

**Strategy**: Use `notify` crate as default, with fallback to polling for edge cases.

**Key Types**:

```rust
use notify::{Watcher, RecursiveMode, Event, EventKind};

/// File watcher with rotation detection
pub struct FileWatcher {
    /// File path being watched
    path: PathBuf,

    /// Current file handle
    file: Option<tokio::fs::File>,

    /// File metadata (for rotation detection)
    metadata: FileMetadata,

    /// notify watcher (inotify/kqueue/FSEvents)
    watcher: Box<dyn Watcher>,

    /// Partial line buffer (incomplete lines)
    line_buffer: Vec<u8>,

    /// Read buffer (64KB)
    read_buffer: [u8; 65536],

    /// Source ID
    source_id: SourceId,
}

struct FileMetadata {
    inode: u64,
    size: u64,
    modified: SystemTime,
}

impl FileWatcher {
    pub async fn new(path: PathBuf, source_id: SourceId) -> Result<Self, SourceError> {
        // Initialize notify watcher
        // Open file
        // Store initial metadata
    }

    async fn detect_rotation(&mut self) -> Result<bool, SourceError> {
        // Check if inode changed
        // Check if file size decreased
        // Reopen file if rotation detected
    }

    async fn read_lines(&mut self) -> Result<Vec<LogLine>, SourceError> {
        // Read up to 64KB
        // Split into lines
        // Handle partial lines (buffer until \n)
        // Emit complete lines
    }
}

#[async_trait]
impl LineSource for FileWatcher {
    async fn next_line(&mut self) -> Result<Option<LogLine>, SourceError> {
        loop {
            // Wait for notify event or timeout
            // Check for rotation
            // Read new lines
            // Return first line
        }
    }

    fn source_id(&self) -> SourceId {
        self.source_id
    }

    fn metadata(&self) -> &SourceMetadata {
        &self.metadata
    }
}
```

**Rotation Detection Algorithm**:
1. On each read, compare current (device, inode) with stored
2. If inode changed: rotation occurred, reopen file
3. If size decreased: truncation or rotation, seek to start
4. Update stored metadata after each check

**Platform Handling**:
- Linux: `notify` uses inotify (efficient)
- macOS: `notify` uses FSEvents (efficient)
- Windows: `notify` uses ReadDirectoryChangesW
- Network FS: `notify` falls back to polling (configurable interval)

---

### 3.3 rtail-buffer: Circular Buffer

**Purpose**: Efficient, bounded-memory storage for log lines.

**Key Types**:

```rust
use std::collections::VecDeque;

/// Circular buffer with dual limits (lines and bytes)
pub struct CircularBuffer {
    /// Stored lines (VecDeque for efficient push/pop)
    lines: VecDeque<Arc<LogLine>>,

    /// Current byte usage
    total_bytes: usize,

    /// Maximum lines to store
    max_lines: usize,

    /// Maximum bytes to store
    max_bytes: usize,

    /// Statistics
    stats: BufferStats,
}

pub struct BufferStats {
    /// Total lines ever added
    pub total_lines: u64,

    /// Lines dropped due to limit
    pub dropped_lines: u64,

    /// Oldest timestamp in buffer
    pub oldest_timestamp: Option<SystemTime>,

    /// Newest timestamp in buffer
    pub newest_timestamp: Option<SystemTime>,
}

impl CircularBuffer {
    pub fn new(max_lines: usize, max_bytes: usize) -> Self {
        Self {
            lines: VecDeque::with_capacity(max_lines),
            total_bytes: 0,
            max_lines,
            max_bytes,
            stats: BufferStats::default(),
        }
    }

    pub fn push(&mut self, line: Arc<LogLine>) {
        // Update statistics
        self.stats.total_lines += 1;

        // Check limits and evict if needed
        while self.lines.len() >= self.max_lines || self.total_bytes >= self.max_bytes {
            if let Some(evicted) = self.lines.pop_front() {
                self.total_bytes -= evicted.content.len();
                self.stats.dropped_lines += 1;
            } else {
                break;
            }
        }

        // Add new line
        self.total_bytes += line.content.len();
        self.lines.push_back(line);
    }

    pub fn search(&self, pattern: &Regex) -> Vec<usize> {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, line)| pattern.is_match(&line.content))
            .map(|(idx, _)| idx)
            .collect()
    }

    pub fn slice(&self, range: Range<usize>) -> &[Arc<LogLine>] {
        // VecDeque makes_contiguous() for zero-copy slice
        &self.lines.make_contiguous()[range]
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.total_bytes = 0;
    }
}
```

**Performance Characteristics**:
- **Push**: O(1) amortized (VecDeque)
- **Pop (eviction)**: O(1) (pop_front on VecDeque)
- **Search**: O(n) linear scan (acceptable for typical buffer sizes)
- **Slice**: O(1) after make_contiguous() (zero-copy view)

**Memory Efficiency**:
- Use `Arc<LogLine>` to share lines between buffer and display
- VecDeque is more efficient than Vec with memmove
- No unnecessary allocations during eviction

---

### 3.4 rtail-filter: Regex Filtering and Coloring

**Purpose**: Apply regex-based filters and color schemes to log lines.

**Key Types**:

```rust
use regex::{Regex, RegexSet};

/// Filter pipeline applies filters and colors
pub struct FilterPipeline {
    /// Compiled positive filters (show only)
    positive_filters: RegexSet,

    /// Compiled negative filters (hide)
    negative_filters: RegexSet,

    /// Color scheme to apply
    color_scheme: Arc<ColorScheme>,

    /// Regex compilation cache
    cache: RegexCache,
}

pub struct ColorScheme {
    pub name: String,
    pub rules: Vec<ColorRule>,
}

pub struct ColorRule {
    pub pattern: Regex,
    pub match_type: MatchType,
    pub style: Style,
    pub priority: u8,
}

pub enum MatchType {
    FullLine,        // Color entire line
    Substring,       // Color only matching substring
}

pub struct Style {
    pub foreground: Color,
    pub background: Option<Color>,
    pub bold: bool,
    pub underline: bool,
    pub italic: bool,
}

impl FilterPipeline {
    pub fn new(
        positive_patterns: &[String],
        negative_patterns: &[String],
        color_scheme: Arc<ColorScheme>,
    ) -> Result<Self, regex::Error> {
        let positive_filters = RegexSet::new(positive_patterns)?;
        let negative_filters = RegexSet::new(negative_patterns)?;

        Ok(Self {
            positive_filters,
            negative_filters,
            color_scheme,
            cache: RegexCache::new(),
        })
    }

    pub fn apply(&self, line: &LogLine) -> FilterResult {
        // 1. Check negative filters (hide)
        if self.negative_filters.is_match(&line.content) {
            return FilterResult::Suppress;
        }

        // 2. Check positive filters (show only)
        if !self.positive_filters.is_empty() && !self.positive_filters.is_match(&line.content) {
            return FilterResult::Suppress;
        }

        // 3. Apply color scheme
        let styled_line = self.apply_colors(line);

        FilterResult::Show(styled_line)
    }

    fn apply_colors(&self, line: &LogLine) -> StyledLine {
        // Iterate through color rules by priority
        for rule in &self.color_scheme.rules {
            if rule.pattern.is_match(&line.content) {
                return StyledLine {
                    content: line.content.clone(),
                    style: rule.style.clone(),
                };
            }
        }

        // No match, default style
        StyledLine::default(line)
    }
}

pub enum FilterResult {
    Show(StyledLine),
    Suppress,
}

pub struct StyledLine {
    pub content: Cow<'static, str>,
    pub style: Style,
    pub segments: Vec<StyledSegment>,  // For substring coloring
}

pub struct StyledSegment {
    pub text: String,
    pub style: Style,
}
```

**Optimizations**:
- **RegexSet**: Test multiple patterns simultaneously (faster than sequential)
- **Early termination**: Return immediately on negative filter match
- **Lazy coloring**: Only apply colors to visible lines (defer for scrollback)
- **Regex caching**: Compiled regexes stored in Arc, shared across windows

**Property-Based Testing**:
- Test that positive + negative filters never both match
- Test that filter order doesn't affect results (RegexSet is unordered)
- Test that color priority is respected

---

### 3.5 rtail-config: Configuration Parsing

**Purpose**: Parse TOML configuration with backward compatibility for multitail.conf.

**Dual-Format Strategy**:

```rust
pub enum ConfigFormat {
    Toml(TomlConfig),
    Legacy(MultitailConfig),
}

pub struct ConfigParser {
    legacy_converter: LegacyConverter,
}

impl ConfigParser {
    pub fn parse_file(path: &Path) -> Result<Config, ConfigError> {
        let content = std::fs::read_to_string(path)?;

        // Auto-detect format
        if Self::is_toml(&content) {
            Self::parse_toml(&content)
        } else {
            Self::parse_legacy(&content)
        }
    }

    fn is_toml(content: &str) -> bool {
        // Check for TOML-specific syntax ([sections], key = value)
        content.contains('[') || content.contains('=')
    }

    fn parse_toml(content: &str) -> Result<Config, ConfigError> {
        let toml_config: TomlConfig = toml::from_str(content)?;
        Ok(toml_config.into())
    }

    fn parse_legacy(content: &str) -> Result<Config, ConfigError> {
        let legacy_config = LegacyParser::parse(content)?;
        let toml_config = LegacyConverter::convert(legacy_config)?;
        Ok(toml_config.into())
    }
}
```

**TOML Schema**:

```toml
[global]
buffer_lines = 2000
buffer_bytes = 10485760
status_line = "bottom"  # or "top" or "none"
follow_all = true
tab_width = 4

[[source]]
type = "file"
path = "/var/log/syslog"
label = "System Log"
follow = true
initial_lines = 10
buffer_lines = 5000  # Override global

[source.filters]
include = ["ERROR|WARN"]
exclude = ["DEBUG"]
case_insensitive = false

[[source]]
type = "command"
command = "docker logs -f myapp"
restart_on_exit = true
restart_interval = "5s"
clear_on_restart = false

[[source]]
type = "syslog_server"
protocol = "udp"
bind = "0.0.0.0:514"

[color_scheme.custom]
[[color_scheme.custom.patterns]]
pattern = "ERROR"
match_type = "full_line"
foreground = "red"
background = "black"
bold = true

[[color_scheme.custom.patterns]]
pattern = "WARN"
match_type = "full_line"
foreground = "yellow"

[color_scheme_mapping]
".*syslog.*" = "syslog"
".*apache.*" = "apache_access"
```

**Legacy Parser**:
- Use `nom` parser combinator for robust parsing
- Handle line-based directives (colorscheme:, cs_re:, etc.)
- Convert to TOML structure in-memory
- Emit warnings for unsupported directives

**Conversion Tool**:
```bash
rtail --convert-config ~/.multitailrc > ~/.config/rtail/config.toml
```

---

### 3.6 rtail-tui: Terminal User Interface

**Purpose**: Render UI and handle user input using ratatui.

**Key Types**:

```rust
use ratatui::{
    backend::CrosstermBackend,
    Terminal, Frame,
    widgets::{Block, Borders, List, ListItem, Paragraph},
    layout::{Layout, Constraint, Direction},
    style::{Style, Color, Modifier},
};

pub struct App {
    /// All windows
    windows: Vec<Window>,

    /// Current layout (horizontal or vertical split)
    layout: LayoutManager,

    /// Which window has focus
    focus: WindowId,

    /// Current interaction mode
    mode: InteractionMode,

    /// Terminal instance
    terminal: Terminal<CrosstermBackend<std::io::Stdout>>,
}

pub enum InteractionMode {
    Normal,
    Search { query: String, results: Vec<usize> },
    Command { input: String },
    Scrollback { window_id: WindowId, offset: usize },
    Help,
}

pub struct Window {
    /// Associated source ID
    source_id: SourceId,

    /// Buffer view (viewport into CircularBuffer)
    buffer_view: BufferView,

    /// Scroll position
    scroll_offset: usize,

    /// Auto-scroll enabled
    auto_scroll: bool,

    /// Visibility
    visible: bool,
}

impl App {
    pub async fn run(&mut self) -> Result<(), AppError> {
        // Main event loop
        loop {
            // 1. Render UI
            self.terminal.draw(|f| self.render(f))?;

            // 2. Handle events (with 60 FPS cap)
            if crossterm::event::poll(Duration::from_millis(16))? {
                match crossterm::event::read()? {
                    Event::Key(key) => self.handle_key(key).await?,
                    Event::Mouse(mouse) => self.handle_mouse(mouse).await?,
                    Event::Resize(w, h) => self.handle_resize(w, h).await?,
                }
            }

            // 3. Update data (check channels for new lines)
            self.update_buffers().await?;

            // 4. Check for quit
            if self.should_quit {
                break;
            }
        }

        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        // Calculate layout
        let chunks = self.layout.calculate(frame.size());

        // Render each window
        for (window, chunk) in self.windows.iter().zip(chunks) {
            self.render_window(frame, window, chunk);
        }

        // Render mode-specific overlays
        match &self.mode {
            InteractionMode::Search { query, results } => {
                self.render_search_overlay(frame, query, results);
            }
            InteractionMode::Help => {
                self.render_help_overlay(frame);
            }
            _ => {}
        }
    }

    fn render_window(&self, frame: &mut Frame, window: &Window, area: Rect) {
        // Status line
        let status = self.create_status_line(window);

        // Data lines from buffer
        let lines: Vec<ListItem> = window.buffer_view
            .visible_lines()
            .map(|line| self.style_line(line))
            .map(ListItem::new)
            .collect();

        let list = List::new(lines)
            .block(Block::default().borders(Borders::ALL).title(status));

        frame.render_widget(list, area);
    }

    async fn handle_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        match self.mode {
            InteractionMode::Normal => {
                match key.code {
                    KeyCode::Char('q') => self.should_quit = true,
                    KeyCode::Char('a') => self.add_window().await?,
                    KeyCode::Char('d') => self.delete_window()?,
                    KeyCode::Char('b') => self.enter_scrollback()?,
                    KeyCode::Char('/') => self.enter_search()?,
                    KeyCode::Char('p') => self.toggle_pause_all()?,
                    // ... more commands
                    _ => {}
                }
            }
            InteractionMode::Search { ref mut query, .. } => {
                // Handle search input
            }
            _ => {}
        }

        Ok(())
    }
}
```

**Rendering Strategy**:
- **60 FPS cap**: Max 60 frames per second (16ms between frames)
- **Dirty tracking**: Only redraw changed windows
- **Virtual scrolling**: Render only visible lines
- **Double buffering**: ratatui handles this internally

**Input Handling**:
- crossterm for event handling
- Vim-like keybindings by default
- Configurable keymaps
- Mouse support (scrolling, clicking splits)

---

### 3.7 rtail-syslog: Network Syslog Server

**Purpose**: Act as syslog receiver for remote logging (optional feature).

**Key Types**:

```rust
use tokio::net::{TcpListener, UdpSocket};

pub struct SyslogServer {
    tcp_listener: Option<TcpListener>,
    udp_socket: Option<UdpSocket>,
    parser: SyslogParser,
    line_tx: mpsc::Sender<LogLine>,
}

impl SyslogServer {
    pub async fn run(&mut self) -> Result<(), SyslogError> {
        loop {
            tokio::select! {
                // Handle TCP connections
                tcp_accept = async { self.tcp_listener.as_mut().unwrap().accept().await }, if self.tcp_listener.is_some() => {
                    let (stream, addr) = tcp_accept?;
                    let tx = self.line_tx.clone();
                    let parser = self.parser.clone();

                    // Spawn per-connection task
                    tokio::spawn(async move {
                        handle_tcp_client(stream, addr, parser, tx).await
                    });
                }

                // Handle UDP datagrams
                udp_recv = async {
                    let mut buf = vec![0u8; 65536];
                    self.udp_socket.as_ref().unwrap().recv_from(&mut buf).await
                }, if self.udp_socket.is_some() => {
                    let (len, addr) = udp_recv?;
                    let message = &buf[..len];

                    // Parse and send inline (UDP is connectionless)
                    if let Ok(log_line) = self.parser.parse_rfc3164(message) {
                        let _ = self.line_tx.send(log_line).await;
                    }
                }
            }
        }
    }
}

pub struct SyslogParser {
    // RFC 3164 (BSD syslog) parser
    // RFC 5424 (new syslog) parser
}

impl SyslogParser {
    pub fn parse_rfc3164(&self, message: &[u8]) -> Result<LogLine, ParseError> {
        // Parse: <priority>timestamp hostname tag: message
        // Example: <13>Jan 27 10:30:00 server1 app[1234]: Error occurred
    }

    pub fn parse_rfc5424(&self, message: &[u8]) -> Result<LogLine, ParseError> {
        // Parse structured data format
    }
}
```

**Features**:
- Concurrent TCP connections (one task per client)
- UDP datagram handling (inline processing)
- RFC 3164 and RFC 5424 parsing
- Optional TLS support (rustls)

---

## 4. Data Flow Architecture

### 4.1 Message Passing Design

```
┌─────────────┐
│ FileWatcher │──┐
│   Task 1    │  │
└─────────────┘  │
                 │    ┌──────────────┐     ┌──────────────┐
┌─────────────┐  ├───▶│ Filter       │────▶│ Buffer       │
│ FileWatcher │──┤    │ Pipeline     │     │ Manager      │
│   Task 2    │  │    │   (mpsc)     │     │  (single)    │
└─────────────┘  │    └──────────────┘     └──────────────┘
                 │           │                      │
┌─────────────┐  │           │                      │
│ FileWatcher │──┘           ▼                      ▼
│   Task N    │       ┌──────────────┐     ┌──────────────┐
└─────────────┘       │ Statistics   │     │ TUI Renderer │
                      │ Collector    │     │  (single)    │
                      └──────────────┘     └──────────────┘
                                                   │
                                                   ▼
                                           ┌──────────────┐
                                           │ User Input   │
                                           │ Handler      │
                                           └──────────────┘
```

### 4.2 Channel Types

```rust
// Raw lines from sources to filter pipeline
pub type LineChannel = mpsc::Sender<(SourceId, LogLine)>;

// Filtered/styled lines to buffer manager
pub type ProcessedLineChannel = mpsc::Sender<(SourceId, StyledLine)>;

// UI events (keypresses, mouse, resize)
pub type EventChannel = mpsc::Receiver<UiEvent>;

// Commands to file watchers (pause, resume, close)
pub type ControlChannel = mpsc::Sender<WatcherCommand>;
```

### 4.3 Shared State

**Read-Heavy State** (Arc<RwLock<T>>):
- Configuration (rarely changes)
- Color schemes (static after load)
- Filter definitions (updated via UI, infrequent)

**Write-Heavy State** (owned by single task):
- CircularBuffer (owned by BufferManager task)
- TUI state (owned by render task)
- File positions (owned by FileWatcher tasks)

**Rationale**: Minimize lock contention by using message passing where possible, shared state only for truly shared, read-heavy data.

---

## 5. Test-Driven Development Approach

### 5.1 Test Pyramid

```
                       ┌──────────────────┐
                       │  Manual/Visual   │  (5%)
                       │      Tests       │
                       └──────────────────┘
                ┌────────────────────────────┐
                │    Integration Tests       │  (15%)
                │  (End-to-end scenarios)     │
                └────────────────────────────┘
         ┌─────────────────────────────────────────┐
         │         Property-Based Tests            │  (20%)
         │  (Fuzzing buffer, filter logic)         │
         └─────────────────────────────────────────┘
  ┌──────────────────────────────────────────────────────┐
  │                  Unit Tests                           │  (60%)
  │  (Per-crate, per-module, per-function)                │
  └──────────────────────────────────────────────────────┘
```

### 5.2 TDD Workflow

**Red-Green-Refactor Cycle**:

1. **RED**: Write failing test for new feature
   ```rust
   #[tokio::test]
   async fn test_circular_buffer_eviction() {
       let mut buffer = CircularBuffer::new(2, 1000);
       buffer.push(Arc::new(make_line("line1")));
       buffer.push(Arc::new(make_line("line2")));
       buffer.push(Arc::new(make_line("line3")));

       // Assert: oldest line evicted
       assert_eq!(buffer.len(), 2);
       assert_eq!(buffer.lines[0].content, "line2");
   }
   ```

2. **GREEN**: Implement minimal code to pass test
   ```rust
   impl CircularBuffer {
       pub fn push(&mut self, line: Arc<LogLine>) {
           if self.lines.len() >= self.max_lines {
               self.lines.pop_front();
           }
           self.lines.push_back(line);
       }
   }
   ```

3. **REFACTOR**: Improve code while keeping tests green
   ```rust
   impl CircularBuffer {
       pub fn push(&mut self, line: Arc<LogLine>) {
           // Refactor: also check byte limit
           while self.lines.len() >= self.max_lines || self.total_bytes >= self.max_bytes {
               if let Some(evicted) = self.lines.pop_front() {
                   self.total_bytes -= evicted.content.len();
               } else {
                   break;
               }
           }

           self.total_bytes += line.content.len();
           self.lines.push_back(line);
       }
   }
   ```

### 5.3 Property-Based Testing

Use `quickcheck` or `proptest` for complex behaviors:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn buffer_never_exceeds_limits(lines in prop::collection::vec(any::<String>(), 0..1000)) {
        let max_lines = 100;
        let max_bytes = 10000;
        let mut buffer = CircularBuffer::new(max_lines, max_bytes);

        for line_str in lines {
            let line = Arc::new(LogLine {
                timestamp: SystemTime::now(),
                source_id: SourceId(0),
                content: Cow::Owned(line_str),
                raw_bytes: None,
            });
            buffer.push(line);
        }

        // Property: buffer never exceeds limits
        assert!(buffer.len() <= max_lines);
        assert!(buffer.total_bytes <= max_bytes);
    }
}
```

### 5.4 Integration Tests

Test end-to-end scenarios:

```rust
#[tokio::test]
async fn test_basic_file_tailing() {
    // 1. Create temp file
    let temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "line1").unwrap();

    // 2. Start RTAIL
    let mut app = App::new(Config {
        sources: vec![SourceConfig::File {
            path: temp_file.path().to_path_buf(),
            follow: true,
        }],
        ..Default::default()
    });

    let app_handle = tokio::spawn(async move {
        app.run().await
    });

    // 3. Wait for initial load
    tokio::time::sleep(Duration::from_millis(100)).await;

    // 4. Append lines
    writeln!(temp_file, "line2").unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;

    // 5. Verify buffer contains both lines
    let buffer = app.get_buffer(source_id);
    assert_eq!(buffer.len(), 2);
    assert_eq!(buffer.lines[0].content, "line1");
    assert_eq!(buffer.lines[1].content, "line2");

    // 6. Cleanup
    app.quit().await;
    app_handle.await.unwrap();
}
```

### 5.5 Compatibility Tests

Compare RTAIL output with multitail:

```bash
#!/bin/bash
# tests/compat/compare.sh

test_case=$1

# Generate test log
./generate_test_log.sh > test.log

# Run both implementations
timeout 5s multitail -e "ERROR" test.log > /tmp/multitail.out 2>&1 &
MT_PID=$!

timeout 5s rtail --filter "ERROR" test.log > /tmp/rtail.out 2>&1 &
RT_PID=$!

wait $MT_PID $RT_PID

# Compare (allowing for minor differences)
diff <(sort /tmp/multitail.out) <(sort /tmp/rtail.out) || {
    echo "FAIL: Output differs"
    exit 1
}

echo "PASS: $test_case"
```

---

## 6. Performance Targets and Optimizations

### 6.1 Benchmark Targets

| Metric | Target | Rationale |
|--------|--------|-----------|
| Aggregate throughput | 1M lines/sec | Modern SSDs can produce this |
| Per-file throughput | 100K lines/sec | Typical log volume |
| UI render latency | <16ms (60 FPS) | Smooth user experience |
| Memory footprint | <100MB | Typical workload (10 files, 1K lines each) |
| Startup time | <100ms | Instant feel |

### 6.2 Optimization Strategies

**1. Parallel File Reading**
- One tokio task per file
- Concurrent I/O operations
- No single-threaded bottleneck

**2. Batch Regex Application**
- Process lines in chunks for better cache locality
- Use RegexSet to test multiple patterns at once

**3. Lazy Coloring**
- Only colorize visible viewport lines
- Defer coloring for scrollback until viewed

**4. Zero-Copy Paths**
- Use `Cow<'static, str>` for unchanged lines
- Use `Arc<LogLine>` to share between buffer and display

**5. Efficient Data Structures**
- VecDeque for O(1) push/pop
- HashMap for O(1) source lookups
- RegexSet for parallel pattern matching

### 6.3 Profiling and Measurement

Use Criterion for benchmarks:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_filter_pipeline(c: &mut Criterion) {
    let pipeline = FilterPipeline::new(
        &["ERROR|WARN|FATAL".to_string()],
        &["DEBUG".to_string()],
        Arc::new(load_color_scheme("syslog")),
    ).unwrap();

    let lines = generate_log_lines(10000);

    c.bench_function("filter_10k_lines", |b| {
        b.iter(|| {
            for line in &lines {
                black_box(pipeline.apply(line));
            }
        });
    });
}

criterion_group!(benches, bench_filter_pipeline);
criterion_main!(benches);
```

Run with: `cargo bench`

---

## 7. Deployment and Distribution

### 7.1 Binary Releases

**Targets**:
- `x86_64-unknown-linux-gnu` (Linux, glibc)
- `x86_64-unknown-linux-musl` (Linux, static)
- `aarch64-unknown-linux-gnu` (Linux ARM, glibc)
- `aarch64-unknown-linux-musl` (Linux ARM, static)
- `x86_64-apple-darwin` (macOS Intel)
- `aarch64-apple-darwin` (macOS Apple Silicon)
- `x86_64-pc-windows-gnu` (Windows, via WSL or native)

**Build Script**:
```bash
#!/bin/bash
# build-release.sh

targets=(
    "x86_64-unknown-linux-musl"
    "aarch64-unknown-linux-musl"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
)

for target in "${targets[@]}"; do
    echo "Building for $target..."
    cross build --release --target "$target"

    # Strip binary
    strip "target/$target/release/rtail" || true

    # Create tarball
    tar czf "rtail-$target.tar.gz" -C "target/$target/release" rtail
done
```

### 7.2 Package Managers

**Homebrew** (macOS/Linux):
```ruby
class Rtail < Formula
  desc "Modern Rust rewrite of multitail"
  homepage "https://github.com/yourusername/rtail"
  url "https://github.com/yourusername/rtail/archive/v0.1.0.tar.gz"
  sha256 "..."

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    system "#{bin}/rtail", "--version"
  end
end
```

**Cargo**:
```bash
cargo install rtail
```

**APT/RPM**: Distribute .deb and .rpm packages via packagecloud or GitHub releases.

**AUR** (Arch Linux): Community-maintained PKGBUILD.

---

## 8. Risk Mitigation

### 8.1 Technical Risks

| Risk | Mitigation |
|------|------------|
| Async overhead for small files | Benchmark early; consider sync mode for <10 files |
| ratatui limitations vs ncurses | Prototype complex UI early; contribute patches upstream |
| notify crate bugs | Provide fallback to polling mode; maintain TailCommand strategy |
| Cross-platform compatibility | CI matrix (Linux, macOS, Windows); test on all platforms |

### 8.2 Feature Completeness Risks

| Risk | Mitigation |
|------|------------|
| Missing obscure multitail features | Comprehensive feature audit before Phase 1; community beta testing |
| Performance regression vs multitail | Benchmark suite from day 1; CI performance regression detection |
| Config migration complexity | Extensive testing of legacy parser; migration tool with validation |

---

## 9. Success Criteria

### 9.1 Functional Requirements

- [ ] 85% feature parity with multitail (per feature triage)
- [ ] Parse all in-scope multitail.conf syntax
- [ ] Pass compatibility test suite (95%+ match for included features)
- [ ] Support 50+ predefined color schemes

### 9.2 Non-Functional Requirements

- [ ] <100ms startup time
- [ ] Handle 1M lines/sec aggregate throughput
- [ ] <100MB memory for typical workload
- [ ] <16ms render latency (60 FPS)
- [ ] Cross-platform: Linux, macOS, Windows

### 9.3 Quality Requirements

- [ ] >80% code coverage (all crates)
- [ ] Zero clippy warnings (strict mode)
- [ ] Documentation for all public APIs
- [ ] Comprehensive user manual
- [ ] TDD approach (tests written before implementation)

---

## 10. Conclusion

RTAIL's architecture leverages modern Rust patterns to deliver a safer, faster, more maintainable log monitoring tool while preserving multitail's core user experience. The async-first design, cross-platform approach, and TDD methodology ensure high quality and reliability.

**Key Differentiators**:
- **Safety**: Rust's ownership system prevents memory errors and data races
- **Performance**: Async I/O and parallel file reading utilize modern hardware
- **Maintainability**: Clear module boundaries, comprehensive tests, minimal platform-specific code
- **User Experience**: 85% feature parity with improved error handling

**Next Steps**: Proceed to implementation Phase 1 (Core Foundation) with TDD approach.

---

## References

- **Tokio async runtime**: https://tokio.rs/
- **Ratatui TUI library**: https://ratatui.rs/
- **Notify file watcher**: https://docs.rs/notify/
- **Regex crate**: https://docs.rs/regex/
- **TOML parser**: https://docs.rs/toml/
- **Multitail source**: `/Users/kbpd943/src/opensource/multitail`
