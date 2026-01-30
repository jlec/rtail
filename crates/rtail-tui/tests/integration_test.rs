//! Integration tests for the full TUI

use rtail_tui::{App, EventLoop, EventLoopConfig, Window};
use rtail_config::Config;
use rtail_buffer::CircularBuffer;
use rtail_core::{SourceId, LogLine};
use std::sync::{Arc, RwLock};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

fn create_test_window_with_lines(label: &str, line_count: usize) -> Window {
    let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
    let source_id = SourceId::new();
    {
        let mut buf = buffer.write().unwrap();
        for i in 0..line_count {
            let line = LogLine::new(source_id, format!("line {}", i));
            buf.push(line);
        }
    }
    Window::new(source_id, label.to_string(), buffer)
}

#[test]
fn test_full_tui_session_simulation() {
    // Create app with multiple windows
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Window 1", 100));
    app.add_window(create_test_window_with_lines("Window 2", 100));
    app.add_window(create_test_window_with_lines("Window 3", 100));

    // Create event loop
    let mut event_loop = EventLoop::with_config(
        EventLoopConfig::new().with_fps(60)
    );

    // Initial state
    assert_eq!(app.windows.len(), 3);
    assert_eq!(app.focus, 0);
    assert!(!app.should_quit);
    assert!(event_loop.is_dirty());

    // Simulate user session
    let events = vec![
        // Move focus down
        Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::empty())),
        // Move focus down again
        Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::empty())),
        // Pause all
        Event::Key(KeyEvent::new(KeyCode::Char('P'), KeyModifiers::empty())),
        // Move focus up
        Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::empty())),
        // Enter scrollback
        Event::Key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty())),
        // Scroll up
        Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::empty())),
        // Exit scrollback
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::empty())),
        // Quit
        Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::empty())),
    ];

    for event in events {
        event_loop.process_event(&mut app, event).unwrap();
        event_loop.tick();
    }

    // Verify final state
    assert!(app.should_quit);
    assert_eq!(app.focus, 1);
    assert!(app.all_paused);
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Normal);
    assert_eq!(event_loop.frame_count, 8);
}

#[test]
fn test_event_loop_dirty_tracking() {
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Test", 50));

    let mut event_loop = EventLoop::new();

    // Initial state is dirty
    assert!(event_loop.is_dirty());

    // Mark as clean
    event_loop.mark_clean();
    assert!(!event_loop.is_dirty());

    // Process key event should mark dirty
    let key_event = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key_event)).unwrap();
    assert!(event_loop.is_dirty());
}

#[test]
fn test_event_loop_resize_handling() {
    let mut app = App::new(Config::default());
    let mut event_loop = EventLoop::new();

    event_loop.mark_clean();
    assert!(!event_loop.is_dirty());

    // Resize event should mark dirty
    event_loop.process_event(&mut app, Event::Resize(100, 50)).unwrap();
    assert!(event_loop.is_dirty());
}

#[test]
fn test_event_loop_fps_calculation() {
    let mut event_loop = EventLoop::with_config(
        EventLoopConfig::new().with_fps(60)
    );

    // Simulate 1 second at 60 FPS
    for _ in 0..60 {
        event_loop.tick();
    }

    let fps = event_loop.calculate_fps(1.0);
    assert_eq!(fps, 60.0);
}

#[test]
fn test_window_management_integration() {
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Window 1", 50));
    app.add_window(create_test_window_with_lines("Window 2", 50));
    app.add_window(create_test_window_with_lines("Window 3", 50));

    let mut event_loop = EventLoop::new();

    // Enter delete mode
    let key = KeyEvent::new(KeyCode::Char('d'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::DeleteWindow);

    // Confirm deletion
    let key = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();

    // Should have deleted window and returned to normal mode
    assert_eq!(app.windows.len(), 2);
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Normal);
}

#[test]
fn test_scrollback_integration() {
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Test", 100));

    let mut event_loop = EventLoop::new();

    // Enter scrollback
    let key = KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Scrollback);

    // Scroll up
    let key = KeyEvent::new(KeyCode::Up, KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert_eq!(app.windows[0].scroll_offset, 1);

    // Scroll down
    let key = KeyEvent::new(KeyCode::Down, KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert_eq!(app.windows[0].scroll_offset, 0);

    // Exit scrollback
    let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Normal);
}

#[test]
fn test_pause_resume_integration() {
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Window 1", 50));
    app.add_window(create_test_window_with_lines("Window 2", 50));

    let mut event_loop = EventLoop::new();

    // Pause focused window
    let key = KeyEvent::new(KeyCode::Char('p'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert!(app.windows[0].paused);
    assert!(!app.windows[1].paused);

    // Pause all windows
    let key = KeyEvent::new(KeyCode::Char('P'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert!(app.all_paused);
    assert!(app.windows[0].paused);
    assert!(app.windows[1].paused);

    // Resume all
    let key = KeyEvent::new(KeyCode::Char('P'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert!(!app.all_paused);
    assert!(!app.windows[0].paused);
    assert!(!app.windows[1].paused);
}

#[test]
fn test_swap_windows_integration() {
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Window 1", 50));
    app.add_window(create_test_window_with_lines("Window 2", 50));
    app.add_window(create_test_window_with_lines("Window 3", 50));
    app.focus = 0;

    let mut event_loop = EventLoop::new();

    // Enter swap mode
    let key = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::SwapWindow);

    // Select window 2 (index 2)
    let key = KeyEvent::new(KeyCode::Char('2'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();

    // Should have swapped and returned to normal mode
    assert_eq!(app.windows[0].label, "Window 3");
    assert_eq!(app.windows[2].label, "Window 1");
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Normal);
}

#[test]
fn test_visibility_toggle_integration() {
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Window 1", 50));
    app.focus = 0;

    let mut event_loop = EventLoop::new();

    assert!(app.windows[0].visible);

    // Toggle visibility
    let key = KeyEvent::new(KeyCode::Char('h'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert!(!app.windows[0].visible);

    // Toggle back
    let key = KeyEvent::new(KeyCode::Char('h'), KeyModifiers::empty());
    event_loop.process_event(&mut app, Event::Key(key)).unwrap();
    assert!(app.windows[0].visible);
}

#[test]
fn test_frame_rate_limiting() {
    let config_30fps = EventLoopConfig::new().with_fps(30);
    let config_60fps = EventLoopConfig::new().with_fps(60);

    assert_eq!(config_30fps.frame_duration_ms(), 33);
    assert_eq!(config_60fps.frame_duration_ms(), 16);
}

#[test]
fn test_complex_user_workflow() {
    // Simulate a complex user workflow
    let mut app = App::new(Config::default());
    app.add_window(create_test_window_with_lines("Window 1", 100));
    app.add_window(create_test_window_with_lines("Window 2", 100));
    app.add_window(create_test_window_with_lines("Window 3", 100));

    let mut event_loop = EventLoop::new();

    // Step 1: Navigate to window 2
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Down, KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.focus, 1);

    // Step 2: Pause window 2
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert!(app.windows[1].paused);

    // Step 3: Enter scrollback
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Scrollback);

    // Step 4: Scroll to top
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Home, KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.windows[1].scroll_offset, 99);

    // Step 5: Exit scrollback
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.mode, rtail_tui::app::InteractionMode::Normal);
    assert_eq!(app.windows[1].scroll_offset, 0); // Reset on exit

    // Step 6: Navigate to window 3
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.focus, 2);

    // Step 7: Delete window 3
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.windows.len(), 2);

    // Step 8: Swap windows
    app.focus = 0;
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    event_loop.process_event(&mut app, Event::Key(
        KeyEvent::new(KeyCode::Char('1'), KeyModifiers::empty())
    )).unwrap();
    event_loop.tick();
    assert_eq!(app.windows[0].label, "Window 2");
    assert_eq!(app.windows[1].label, "Window 1");

    // Verify event loop state
    assert!(event_loop.frame_count > 0);
}
