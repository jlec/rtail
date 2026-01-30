use chrono::Utc;
use rtail_buffer::{BufferLimits, CircularBuffer};
use rtail_config::Config;
use rtail_core::{LogLine, SourceId};
use rtail_tui::{App, Window};
use std::borrow::Cow;
use std::sync::{Arc, RwLock};

#[test]
fn test_render_with_data() {
    // Create buffer with test data
    let mut buffer = CircularBuffer::with_limits(BufferLimits {
        max_lines: Some(100),
        max_bytes: Some(10240),
    });

    // Add test lines
    for i in 1..=10 {
        buffer.push(LogLine {
            timestamp: Utc::now(),
            source_id: SourceId::new(),
            content: Cow::Owned(format!("Test line {}", i)),
            raw_bytes: None,
        });
    }

    let shared_buffer = Arc::new(RwLock::new(buffer));

    // Create window
    let window = Window::new(
        SourceId::new(),
        "Test Log".to_string(),
        shared_buffer.clone(),
    );

    // Create app
    let mut app = App::new(Config::default());
    app.add_window(window);

    // Verify app state
    assert_eq!(app.windows.len(), 1);
    assert_eq!(app.windows[0].label, "Test Log");

    // Check buffer has data
    let buf = shared_buffer.read().unwrap();
    assert_eq!(buf.len(), 10);
}

#[test]
fn test_render_multiple_windows() {
    let mut app = App::new(Config::default());

    // Add three windows
    for i in 1..=3 {
        let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
        let window = Window::new(
            SourceId::new(),
            format!("Window {}", i),
            buffer,
        );
        app.add_window(window);
    }

    assert_eq!(app.windows.len(), 3);
    assert_eq!(app.windows[0].label, "Window 1");
    assert_eq!(app.windows[1].label, "Window 2");
    assert_eq!(app.windows[2].label, "Window 3");
}

#[test]
fn test_focused_window() {
    let mut app = App::new(Config::default());

    let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
    let window = Window::new(SourceId::new(), "Test".to_string(), buffer);
    app.add_window(window);

    app.focus = 0;

    let focused = app.focused_window();
    assert!(focused.is_some());
    assert_eq!(focused.unwrap().label, "Test");
}

#[test]
fn test_focused_window_none() {
    let app = App::new(Config::default());

    // No windows, so focused_window should return None
    assert!(app.focused_window().is_none());
}
