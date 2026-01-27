# RTAIL Implementation Roadmap

## Purpose

This document provides a detailed, phased implementation plan for RTAIL with clear milestones, deliverables, and Test-Driven Development (TDD) workflows for each phase.

## Overview

**Total Estimated Duration**: 16-20 weeks

**Approach**: Test-Driven Development (TDD) throughout
- Write tests BEFORE implementation
- Red-Green-Refactor cycle
- Property-based testing for complex logic
- Integration tests define acceptance criteria

**Phases**:
1. Core Foundation (2-3 weeks)
2. Filtering & Configuration (2 weeks)
3. TUI Implementation (3 weeks)
4. Advanced Features (3-4 weeks)
5. Legacy Compatibility (2 weeks)
6. Network Features (2 weeks)
7. Polish & Performance (2-3 weeks)

---

## Phase 1: Core Foundation (2-3 weeks)

**Goal**: Establish foundation types, file watching, and basic buffering. Can tail single file to stdout.

### Week 1: Core Types and File Watching

**TDD Workflow**:

#### Day 1-2: rtail-core Types

**Tests First**:
```rust
#[test]
fn test_source_id_uniqueness() {
    let id1 = SourceId::new();
    let id2 = SourceId::new();
    assert_ne!(id1, id2);
}

#[test]
fn test_log_line_creation() {
    let line = LogLine {
        timestamp: SystemTime::now(),
        source_id: SourceId(1),
        content: Cow::Borrowed("test line"),
        raw_bytes: None,
    };
    assert_eq!(line.content, "test line");
}

#[async_trait]
trait LineSource {
    async fn next_line(&mut self) -> Result<Option<LogLine>, SourceError>;
    fn source_id(&self) -> SourceId;
}
```

**Implementation**:
- Create `rtail-core` crate
- Implement `SourceId`, `LogLine`, `SourceMetadata`
- Implement `LineSource` trait
- All tests passing

**Deliverable**: `rtail-core/src/lib.rs` with core types

---

#### Day 3-5: File Watching (rtail-watch)

**Tests First**:
```rust
#[tokio::test]
async fn test_file_watcher_basic_tailing() {
    let temp_file = create_temp_file("line1\nline2\n");
    let mut watcher = FileWatcher::new(temp_file.path(), SourceId(1)).await.unwrap();

    let line1 = watcher.next_line().await.unwrap().unwrap();
    assert_eq!(line1.content, "line1");

    let line2 = watcher.next_line().await.unwrap().unwrap();
    assert_eq!(line2.content, "line2");
}

#[tokio::test]
async fn test_file_rotation_detection() {
    let temp_path = PathBuf::from("/tmp/test.log");
    write_file(&temp_path, "line1\n");

    let mut watcher = FileWatcher::new(temp_path.clone(), SourceId(1)).await.unwrap();
    let line1 = watcher.next_line().await.unwrap().unwrap();

    // Simulate rotation (delete and recreate)
    std::fs::remove_file(&temp_path).unwrap();
    write_file(&temp_path, "line2\n");

    let line2 = watcher.next_line().await.unwrap().unwrap();
    assert_eq!(line2.content, "line2");
}

#[tokio::test]
async fn test_partial_line_handling() {
    // Write incomplete line (no newline)
    // Verify watcher buffers it
    // Write rest of line
    // Verify complete line emitted
}
```

**Implementation**:
- Create `rtail-watch` crate
- Implement `FileWatcher` using `notify` crate
- Handle rotation detection (inode changes)
- Buffer partial lines until newline
- All tests passing

**Deliverable**: `rtail-watch/src/file_watcher.rs`

---

### Week 2: Circular Buffer

**TDD Workflow**:

#### Day 6-8: Buffer Implementation

**Property Tests First**:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn buffer_never_exceeds_line_limit(lines in prop::collection::vec(any::<String>(), 0..1000)) {
        let max_lines = 100;
        let mut buffer = CircularBuffer::new(max_lines, usize::MAX);

        for line_str in lines {
            buffer.push(Arc::new(make_log_line(line_str)));
        }

        assert!(buffer.len() <= max_lines);
    }

    #[test]
    fn buffer_never_exceeds_byte_limit(lines in prop::collection::vec(any::<String>(), 0..1000)) {
        let max_bytes = 10000;
        let mut buffer = CircularBuffer::new(usize::MAX, max_bytes);

        for line_str in lines {
            buffer.push(Arc::new(make_log_line(line_str)));
        }

        assert!(buffer.total_bytes() <= max_bytes);
    }

    #[test]
    fn buffer_fifo_ordering(lines in prop::collection::vec(any::<String>(), 10..100)) {
        let mut buffer = CircularBuffer::new(10, usize::MAX);

        for line_str in lines.iter() {
            buffer.push(Arc::new(make_log_line(line_str.clone())));
        }

        // Buffer should contain last 10 lines
        let expected = &lines[lines.len().saturating_sub(10)..];
        for (i, expected_line) in expected.iter().enumerate() {
            assert_eq!(buffer.lines[i].content.as_ref(), expected_line);
        }
    }
}

#[test]
fn test_buffer_search() {
    let mut buffer = CircularBuffer::new(100, 1000000);
    buffer.push(Arc::new(make_log_line("ERROR: failed")));
    buffer.push(Arc::new(make_log_line("INFO: success")));
    buffer.push(Arc::new(make_log_line("ERROR: crashed")));

    let pattern = Regex::new("ERROR").unwrap();
    let matches = buffer.search(&pattern);
    assert_eq!(matches, vec![0, 2]);
}

#[test]
fn test_buffer_clear() {
    let mut buffer = CircularBuffer::new(100, 1000000);
    buffer.push(Arc::new(make_log_line("line1")));
    buffer.push(Arc::new(make_log_line("line2")));

    buffer.clear();

    assert_eq!(buffer.len(), 0);
    assert_eq!(buffer.total_bytes(), 0);
}
```

**Implementation**:
- Create `rtail-buffer` crate
- Implement `CircularBuffer` using `VecDeque`
- Dual limits (lines AND bytes)
- FIFO eviction
- Search functionality
- All tests passing (including property tests)

**Deliverable**: `rtail-buffer/src/circular.rs`

---

#### Day 9-10: CLI Argument Parsing

**Tests First**:
```rust
#[test]
fn test_parse_single_file() {
    let args = vec!["rtail", "/var/log/syslog"];
    let config = parse_args(args).unwrap();

    assert_eq!(config.sources.len(), 1);
    assert!(matches!(config.sources[0], SourceConfig::File { .. }));
}

#[test]
fn test_parse_multiple_files() {
    let args = vec!["rtail", "file1.log", "file2.log", "file3.log"];
    let config = parse_args(args).unwrap();

    assert_eq!(config.sources.len(), 3);
}

#[test]
fn test_parse_buffer_size() {
    let args = vec!["rtail", "--buffer-lines", "5000", "file.log"];
    let config = parse_args(args).unwrap();

    assert_eq!(config.buffer_lines, 5000);
}

#[test]
fn test_parse_follow_mode() {
    let args = vec!["rtail", "--follow", "file.log"];
    let config = parse_args(args).unwrap();

    if let SourceConfig::File { follow, .. } = &config.sources[0] {
        assert!(follow);
    } else {
        panic!("Expected File source");
    }
}
```

**Implementation**:
- Use `clap` for argument parsing
- Support basic flags: `--buffer-lines`, `--follow`, `--help`, `--version`
- Parse multiple file paths
- All tests passing

**Deliverable**: `rtail/src/cli.rs`

---

### Week 3: Integration and Stdout Output

#### Day 11-15: Integration Tests

**Integration Tests First**:
```rust
#[tokio::test]
async fn test_tail_single_file_to_stdout() {
    // Create temp file with content
    let temp_file = create_temp_file("line1\nline2\nline3\n");

    // Run rtail binary (via std::process::Command)
    let output = Command::new("cargo")
        .args(&["run", "--", temp_file.path().to_str().unwrap()])
        .output()
        .unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("line1"));
    assert!(stdout.contains("line2"));
    assert!(stdout.contains("line3"));
}

#[tokio::test]
async fn test_follow_appended_lines() {
    let temp_file = create_temp_file("initial\n");

    // Start rtail in background
    let mut child = Command::new("cargo")
        .args(&["run", "--", "--follow", temp_file.path().to_str().unwrap()])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    // Wait a bit
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Append new line
    append_to_file(temp_file.path(), "appended\n");

    // Wait and collect output
    tokio::time::sleep(Duration::from_millis(500)).await;
    child.kill().unwrap();

    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();

    assert!(stdout.contains("initial"));
    assert!(stdout.contains("appended"));
}
```

**Implementation**:
- Create `rtail/src/main.rs`
- Wire together: CLI parsing → FileWatcher → Buffer → stdout
- Simple event loop (no TUI yet, just print to stdout)
- All integration tests passing

**Deliverable**: Working `rtail` binary that tails files to stdout

---

### Phase 1 Milestone

**Acceptance Criteria**:
- ✅ Can monitor single file and print to stdout
- ✅ Handles log rotation gracefully
- ✅ Buffers lines with configurable limits
- ✅ All unit tests passing (>80% coverage)
- ✅ All integration tests passing
- ✅ Property tests validate buffer behavior

**Demo**:
```bash
cargo build --release
./target/release/rtail /var/log/syslog
# Should print new lines as they appear
```

---

## Phase 2: Filtering & Configuration (2 weeks)

**Goal**: Add regex filtering, color schemes, and TOML configuration.

### Week 4: Regex Filtering

**TDD Workflow**:

#### Day 16-18: Filter Pipeline

**Tests First**:
```rust
#[test]
fn test_positive_filter_matching() {
    let pipeline = FilterPipeline::new(
        &["ERROR|WARN".to_string()],
        &[],
        Arc::new(ColorScheme::default()),
    ).unwrap();

    let error_line = make_log_line("ERROR: failed");
    let info_line = make_log_line("INFO: success");

    assert!(matches!(pipeline.apply(&error_line), FilterResult::Show(_)));
    assert!(matches!(pipeline.apply(&info_line), FilterResult::Suppress));
}

#[test]
fn test_negative_filter_excluding() {
    let pipeline = FilterPipeline::new(
        &[],
        &["DEBUG".to_string()],
        Arc::new(ColorScheme::default()),
    ).unwrap();

    let debug_line = make_log_line("DEBUG: trace");
    let info_line = make_log_line("INFO: success");

    assert!(matches!(pipeline.apply(&debug_line), FilterResult::Suppress));
    assert!(matches!(pipeline.apply(&info_line), FilterResult::Show(_)));
}

#[test]
fn test_filter_priority_negative_first() {
    let pipeline = FilterPipeline::new(
        &["ERROR".to_string()],
        &["Connection reset".to_string()],
        Arc::new(ColorScheme::default()),
    ).unwrap();

    // Matches both filters: negative wins
    let line = make_log_line("ERROR: Connection reset");
    assert!(matches!(pipeline.apply(&line), FilterResult::Suppress));
}

#[test]
fn test_color_application() {
    let mut scheme = ColorScheme::default();
    scheme.rules.push(ColorRule {
        pattern: Regex::new("ERROR").unwrap(),
        match_type: MatchType::FullLine,
        style: Style {
            foreground: Color::Red,
            background: None,
            bold: true,
            underline: false,
            italic: false,
        },
        priority: 0,
    });

    let pipeline = FilterPipeline::new(&[], &[], Arc::new(scheme)).unwrap();

    let line = make_log_line("ERROR: failed");
    if let FilterResult::Show(styled) = pipeline.apply(&line) {
        assert_eq!(styled.style.foreground, Color::Red);
        assert!(styled.style.bold);
    } else {
        panic!("Expected Show result");
    }
}
```

**Implementation**:
- Create `rtail-filter` crate
- Implement `FilterPipeline`, `ColorScheme`, `ColorRule`
- Use `regex::RegexSet` for efficient matching
- All tests passing

**Deliverable**: `rtail-filter/src/pipeline.rs`

---

#### Day 19-20: Color Scheme Definitions

**Tests First**:
```rust
#[test]
fn test_parse_color_scheme_from_toml() {
    let toml = r#"
        [color_scheme.syslog]
        [[color_scheme.syslog.patterns]]
        pattern = "ERROR"
        match_type = "full_line"
        foreground = "red"
        bold = true
    "#;

    let schemes: HashMap<String, ColorScheme> = toml::from_str(toml).unwrap();
    let syslog = &schemes["syslog"];

    assert_eq!(syslog.rules.len(), 1);
    assert_eq!(syslog.rules[0].style.foreground, Color::Red);
    assert!(syslog.rules[0].style.bold);
}

#[test]
fn test_load_predefined_schemes() {
    // Load built-in schemes
    let schemes = load_predefined_schemes();

    // Should have 50+ schemes
    assert!(schemes.len() >= 50);

    // Test a few key ones
    assert!(schemes.contains_key("syslog"));
    assert!(schemes.contains_key("apache_access"));
    assert!(schemes.contains_key("ssh"));
}
```

**Implementation**:
- Define 50+ color schemes in TOML format
- Embed in binary using `include_str!` macro
- Parse and validate schemes
- All tests passing

**Deliverable**: `rtail-filter/src/schemes/` with scheme definitions

---

### Week 5: TOML Configuration

**TDD Workflow**:

#### Day 21-23: Config Parser

**Tests First**:
```rust
#[test]
fn test_parse_toml_config() {
    let toml = r#"
        [global]
        buffer_lines = 5000
        status_line = "bottom"

        [[source]]
        type = "file"
        path = "/var/log/syslog"
        follow = true

        [[source]]
        type = "command"
        command = "docker logs -f myapp"
    "#;

    let config: TomlConfig = toml::from_str(toml).unwrap();

    assert_eq!(config.global.buffer_lines, 5000);
    assert_eq!(config.sources.len(), 2);
}

#[test]
fn test_config_validation() {
    let invalid_toml = r#"
        [[source]]
        type = "file"
        # Missing required 'path' field
    "#;

    let result: Result<TomlConfig, _> = toml::from_str(invalid_toml);
    assert!(result.is_err());
}

#[test]
fn test_config_precedence_cli_over_file() {
    let file_config = Config {
        buffer_lines: 1000,
        ..Default::default()
    };

    let cli_args = CliArgs {
        buffer_lines: Some(5000),
        ..Default::default()
    };

    let merged = merge_configs(file_config, cli_args);
    assert_eq!(merged.buffer_lines, 5000);  // CLI wins
}
```

**Implementation**:
- Create `rtail-config` crate
- Implement TOML parser using `serde` and `toml` crates
- Config validation
- CLI/config merge logic
- All tests passing

**Deliverable**: `rtail-config/src/toml_parser.rs`

---

#### Day 24-25: Integration with Filtering

**Integration Tests**:
```rust
#[tokio::test]
async fn test_filter_integration() {
    let config = Config {
        sources: vec![SourceConfig::File {
            path: temp_file_path(),
            follow: false,
        }],
        filters: vec!["ERROR|WARN".to_string()],
        ..Default::default()
    };

    // Write test file
    write_file(&temp_file_path(), "INFO: normal\nERROR: bad\nWARN: suspicious\n");

    // Run rtail
    let output = run_rtail_with_config(config).await;

    // Should only show ERROR and WARN lines
    assert!(output.contains("ERROR: bad"));
    assert!(output.contains("WARN: suspicious"));
    assert!(!output.contains("INFO: normal"));
}
```

**Implementation**:
- Integrate filter pipeline into main event loop
- Apply filters before buffering or display
- CLI flags for filters (`--filter`, `--exclude`)
- All tests passing

**Deliverable**: Updated `rtail/src/main.rs` with filtering

---

### Phase 2 Milestone

**Acceptance Criteria**:
- ✅ Can filter logs with regex (positive and negative)
- ✅ Can apply color schemes to output
- ✅ Can load configuration from TOML file
- ✅ CLI arguments override config file
- ✅ 50+ predefined color schemes available
- ✅ All tests passing (unit + integration)

**Demo**:
```bash
# Filter for errors
./target/release/rtail --filter "ERROR|WARN" /var/log/syslog

# With color scheme
./target/release/rtail --color-scheme syslog /var/log/syslog

# From config file
./target/release/rtail --config rtail.toml
```

---

## Phase 3: TUI Implementation (3 weeks)

**Goal**: Interactive terminal UI with multiple windows, keyboard shortcuts, and scrollback.

### Week 6: Basic TUI Rendering

**TDD Workflow**:

#### Day 26-28: Window Rendering

**Tests First**:
```rust
#[test]
fn test_render_single_window() {
    let mut terminal = TestTerminal::new(80, 24);
    let mut app = App::new(Config::default());

    app.render(&mut terminal).unwrap();

    // Verify status line rendered
    let status_line = terminal.get_line(0);
    assert!(status_line.contains("File:"));

    // Verify data area rendered
    let data_line = terminal.get_line(1);
    assert!(!data_line.is_empty());
}

#[test]
fn test_calculate_window_layout() {
    let layout = WindowLayout::new(3, 80, 24);  // 3 windows, 80x24 terminal

    let positions = layout.calculate();

    // Each window should have approximately equal height
    assert_eq!(positions.len(), 3);
    assert!(positions[0].height >= 6);
    assert!(positions[0].height <= 8);
}

#[test]
fn test_styled_line_rendering() {
    let line = StyledLine {
        content: Cow::Borrowed("ERROR: failed"),
        style: Style {
            foreground: Color::Red,
            bold: true,
            ..Default::default()
        },
        segments: vec![],
    };

    let rendered = render_styled_line(&line);

    // Should contain ANSI codes for red + bold
    assert!(rendered.contains("\x1b[31m"));  // Red
    assert!(rendered.contains("\x1b[1m"));   // Bold
}
```

**Implementation**:
- Create `rtail-tui` crate
- Implement basic `App` struct with ratatui
- Window layout calculation
- Status line rendering
- Data line rendering with styles
- All tests passing

**Deliverable**: `rtail-tui/src/app.rs`

---

#### Day 29-30: Input Handling

**Tests First**:
```rust
#[tokio::test]
async fn test_handle_quit_key() {
    let mut app = App::new(Config::default());

    app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::empty())).await.unwrap();

    assert!(app.should_quit);
}

#[tokio::test]
async fn test_handle_pause_key() {
    let mut app = App::new(Config::default());

    app.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::empty())).await.unwrap();

    assert!(app.is_paused());
}

#[tokio::test]
async fn test_handle_add_window_key() {
    let mut app = App::new(Config::default());
    let initial_count = app.windows.len();

    app.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::empty())).await.unwrap();

    // Should prompt for file path (test interaction)
    assert_eq!(app.mode, InteractionMode::AddWindow);
}

#[tokio::test]
async fn test_handle_arrow_keys() {
    let mut app = App::with_windows(vec![window1(), window2(), window3()]);
    app.focus = WindowId(0);

    app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::empty())).await.unwrap();

    assert_eq!(app.focus, WindowId(1));
}
```

**Implementation**:
- Implement input handler with crossterm
- Key bindings for all core commands
- Focus management
- Mode transitions (Normal → Search → Scrollback, etc.)
- All tests passing

**Deliverable**: `rtail-tui/src/input.rs`

---

### Week 7: Interactive Features

#### Day 31-33: Scrollback Mode

**Tests First**:
```rust
#[tokio::test]
async fn test_enter_scrollback_mode() {
    let mut app = App::new(Config::default());
    populate_buffer(&mut app, 100);  // Add 100 lines

    app.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty())).await.unwrap();

    assert!(matches!(app.mode, InteractionMode::Scrollback { .. }));
}

#[tokio::test]
async fn test_scrollback_navigation() {
    let mut app = App::new(Config::default());
    populate_buffer(&mut app, 100);
    app.enter_scrollback().await.unwrap();

    // Initially at bottom
    let initial_offset = app.scrollback_offset();

    // Press Up arrow
    app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::empty())).await.unwrap();

    // Should scroll up
    assert!(app.scrollback_offset() < initial_offset);
}

#[tokio::test]
async fn test_scrollback_search() {
    let mut app = App::new(Config::default());
    populate_buffer(&mut app, 100);  // Lines: "line 0", "line 1", ..., "line 99"
    app.enter_scrollback().await.unwrap();

    // Enter search mode and type "line 42"
    app.enter_search_in_scrollback("line 42").await.unwrap();

    // Should jump to line containing "line 42"
    let visible_lines = app.get_visible_lines();
    assert!(visible_lines.iter().any(|l| l.content == "line 42"));
}
```

**Implementation**:
- Implement scrollback mode
- Keyboard navigation (arrows, page up/down, home/end)
- Search within scrollback
- Save scrollback to file
- All tests passing

**Deliverable**: `rtail-tui/src/scrollback.rs`

---

#### Day 34-35: Window Management

**Tests First**:
```rust
#[tokio::test]
async fn test_add_window() {
    let mut app = App::with_config(Config::default());

    app.add_window(SourceConfig::File {
        path: "/var/log/test.log".into(),
        follow: true,
    }).await.unwrap();

    assert_eq!(app.windows.len(), 1);
}

#[tokio::test]
async fn test_delete_window() {
    let mut app = App::with_windows(vec![window1(), window2()]);

    app.delete_window(WindowId(0)).await.unwrap();

    assert_eq!(app.windows.len(), 1);
}

#[tokio::test]
async fn test_swap_windows() {
    let mut app = App::with_windows(vec![window1(), window2()]);

    let win1_content_before = app.windows[0].get_first_line().clone();
    let win2_content_before = app.windows[1].get_first_line().clone();

    app.swap_windows(WindowId(0), WindowId(1)).await.unwrap();

    let win1_content_after = app.windows[0].get_first_line();
    let win2_content_after = app.windows[1].get_first_line();

    assert_eq!(win1_content_after, &win2_content_before);
    assert_eq!(win2_content_after, &win1_content_before);
}
```

**Implementation**:
- Add window (prompt for file path or command)
- Delete window (with confirmation)
- Swap windows
- Hide/show windows
- All tests passing

**Deliverable**: `rtail-tui/src/window_manager.rs`

---

### Week 8: Polish and Integration

#### Day 36-40: Full TUI Integration

**Integration Tests**:
```rust
#[tokio::test]
async fn test_full_tui_session() {
    // 1. Start app
    let mut app = App::new(Config {
        sources: vec![
            SourceConfig::File { path: "/tmp/test1.log".into(), follow: true },
            SourceConfig::File { path: "/tmp/test2.log".into(), follow: true },
        ],
        ..Default::default()
    });

    // 2. Simulate user session
    let session = vec![
        KeyEvent::new(KeyCode::Down, KeyModifiers::empty()),  // Focus window 2
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::empty()),  // Pause all
        KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty()),  // Scrollback
        KeyEvent::new(KeyCode::Up, KeyModifiers::empty()),  // Scroll up
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::empty()),  // Quit
    ];

    for event in session {
        app.handle_key(event).await.unwrap();
    }

    assert!(app.should_quit);
}
```

**Implementation**:
- Integrate all TUI components
- Full event loop (render + input + data updates)
- 60 FPS frame rate cap
- Dirty tracking for efficient rendering
- All tests passing

**Deliverable**: Working interactive TUI

---

### Phase 3 Milestone

**Acceptance Criteria**:
- ✅ Interactive TUI with multiple windows
- ✅ Keyboard shortcuts for all core commands
- ✅ Scrollback mode with search
- ✅ Window management (add, delete, swap, hide)
- ✅ Responsive (60 FPS rendering)
- ✅ All tests passing

**Demo**:
```bash
./target/release/rtail /var/log/syslog /var/log/auth.log
# Interactive TUI with two windows
# Press 'b' for scrollback, '/' for search, 'q' to quit
```

---

## Phase 4: Advanced Features (3-4 weeks)

**Goal**: Vertical splits, merge mode, diff mode, command execution, wildcard monitoring.

### Week 9-10: Vertical Splits and Merge Mode

**(Similar TDD approach as above phases)**

**Key Tests**:
- Vertical split calculation (2-4 columns)
- Column width configuration
- Merge multiple sources into single window
- Source identification in merged view

**Deliverables**:
- Vertical split layout manager
- Merge window implementation
- Source labeling

---

### Week 11-12: Commands and Diff Mode

**Key Tests**:
- Command execution with stdout/stderr capture
- Auto-restart on exit
- Diff mode (compare successive runs)
- Highlight added/removed/changed lines

**Deliverables**:
- Command monitor (rtail-watch)
- Diff algorithm
- Restart logic

---

### Phase 4 Milestone

**Acceptance Criteria**:
- ✅ Vertical splits working
- ✅ Merge mode combines multiple sources
- ✅ Command execution and monitoring
- ✅ Diff mode shows changes
- ✅ All tests passing

---

## Phase 5: Legacy Compatibility (2 weeks)

**Goal**: Parse multitail.conf format, provide conversion tool.

### Week 13: Legacy Parser

**Tests First**:
```rust
#[test]
fn test_parse_legacy_colorscheme() {
    let legacy = r#"
colorscheme:syslog
cs_re:^.* ERROR.*:red,black,bold
cs_re:^.* WARN.*:yellow,black
"#;

    let schemes = LegacyParser::parse(legacy).unwrap();

    assert_eq!(schemes.len(), 1);
    assert_eq!(schemes["syslog"].rules.len(), 2);
}

#[test]
fn test_convert_legacy_to_toml() {
    let legacy = parse_legacy_config("test.multitailrc").unwrap();
    let toml = LegacyConverter::convert(legacy).unwrap();

    // Verify conversion
    assert_eq!(toml.sources.len(), legacy.sources.len());
}
```

**Implementation**:
- Implement legacy parser (nom-based)
- Convert to TOML structure
- Emit warnings for unsupported features
- Conversion tool CLI

**Deliverable**: Legacy config support

---

### Week 14: Compatibility Testing

**Compatibility Tests**:
- Run both multitail and rtail with same config
- Compare outputs
- Document differences

**Deliverable**: Compatibility test suite

---

## Phase 6: Network Features (2 weeks)

**Goal**: Syslog server mode (TCP/UDP).

### Week 15-16: Syslog Server

**(TDD approach)**

**Key Tests**:
- UDP packet parsing (RFC 3164)
- TCP stream handling
- Concurrent connections
- Syslog message validation

**Deliverable**: rtail-syslog crate

---

## Phase 7: Polish & Performance (2-3 weeks)

**Goal**: Optimization, cross-platform testing, documentation, packaging.

### Week 17: Performance Optimization

**Benchmarks**:
```rust
fn bench_filter_throughput(c: &mut Criterion) {
    let pipeline = create_filter_pipeline();
    let lines = generate_lines(1000000);

    c.bench_function("filter_1M_lines", |b| {
        b.iter(|| {
            for line in &lines {
                black_box(pipeline.apply(line));
            }
        });
    });
}
```

**Goals**:
- 1M lines/sec aggregate throughput
- <16ms render latency
- <100MB memory for typical workload

**Deliverable**: Performance optimizations

---

### Week 18: Cross-Platform Testing

**CI Matrix**:
- Linux (Ubuntu 20.04, 22.04)
- macOS (11, 12, 13)
- Windows (via WSL)

**Deliverable**: CI pipeline with all platforms

---

### Week 19: Documentation and Packaging

**Documentation**:
- User manual
- API documentation (rustdoc)
- Migration guide
- Examples

**Packaging**:
- Binary releases (GitHub)
- Homebrew formula
- Cargo publish
- APT/RPM packages

**Deliverable**: Production-ready release

---

## Summary Timeline

| Phase | Duration | Key Deliverables |
|-------|----------|------------------|
| Phase 1 | 2-3 weeks | Core foundation, file watching, buffering |
| Phase 2 | 2 weeks | Filtering, color schemes, TOML config |
| Phase 3 | 3 weeks | Interactive TUI, scrollback, window mgmt |
| Phase 4 | 3-4 weeks | Advanced features (splits, merge, diff, commands) |
| Phase 5 | 2 weeks | Legacy compatibility, conversion tool |
| Phase 6 | 2 weeks | Syslog server mode |
| Phase 7 | 2-3 weeks | Performance, testing, documentation, packaging |
| **Total** | **16-20 weeks** | **Production-ready RTAIL** |

---

## Success Metrics

**Test Coverage**: >80% for all crates

**Performance Benchmarks**:
- Aggregate throughput: >1M lines/sec
- Render latency: <16ms (60 FPS)
- Memory: <100MB typical
- Startup: <100ms

**Feature Parity**: 85% of multitail features (per triage)

**Quality Gates**:
- Zero clippy warnings
- All tests passing
- Documentation complete
- Successful cross-platform builds

---

## Notes

- **TDD is mandatory**: Write tests before implementation for every feature
- **Integration tests define acceptance**: Phase milestones require passing integration tests
- **Performance testing continuous**: Run benchmarks after each phase
- **Documentation concurrent**: Write docs as features are implemented
- **User feedback early**: Beta releases after Phase 3 for community feedback
