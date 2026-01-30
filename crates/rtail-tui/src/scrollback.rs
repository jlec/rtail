//! Scrollback mode for viewing buffer history

use crate::{App, Result};
use crossterm::event::{KeyCode, KeyEvent};

/// State for scrollback mode
#[derive(Debug, Clone)]
pub struct ScrollbackState {
    /// Current scroll offset (0 = bottom/newest)
    pub offset: usize,

    /// Search query if in search mode
    pub search_query: Option<String>,

    /// Indices of search matches in the buffer
    pub search_matches: Vec<usize>,

    /// Current match index (for next/prev navigation)
    pub current_match: usize,
}

impl ScrollbackState {
    /// Create a new scrollback state
    pub fn new() -> Self {
        Self {
            offset: 0,
            search_query: None,
            search_matches: Vec::new(),
            current_match: 0,
        }
    }

    /// Reset the scrollback state
    pub fn reset(&mut self) {
        self.offset = 0;
        self.search_query = None;
        self.search_matches.clear();
        self.current_match = 0;
    }
}

impl Default for ScrollbackState {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Enter scrollback mode for the focused window
    pub fn enter_scrollback(&mut self) -> Result<()> {
        if self.focused_window().is_some() {
            self.mode = crate::app::InteractionMode::Scrollback;
        }
        Ok(())
    }

    /// Exit scrollback mode
    pub fn exit_scrollback(&mut self) -> Result<()> {
        self.mode = crate::app::InteractionMode::Normal;
        if let Some(window) = self.focused_window_mut() {
            window.scroll_offset = 0;
        }
        Ok(())
    }

    /// Scroll up in the focused window
    pub fn scroll_up(&mut self, lines: usize) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            let buffer = window.buffer.read().unwrap();
            let max_offset = buffer.len().saturating_sub(1);
            window.scroll_offset = window.scroll_offset.saturating_add(lines).min(max_offset);
        }
        Ok(())
    }

    /// Scroll down in the focused window
    pub fn scroll_down(&mut self, lines: usize) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            window.scroll_offset = window.scroll_offset.saturating_sub(lines);
        }
        Ok(())
    }

    /// Scroll to the top of the buffer
    pub fn scroll_to_top(&mut self) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            let buffer = window.buffer.read().unwrap();
            window.scroll_offset = buffer.len().saturating_sub(1);
        }
        Ok(())
    }

    /// Scroll to the bottom of the buffer (newest lines)
    pub fn scroll_to_bottom(&mut self) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            window.scroll_offset = 0;
        }
        Ok(())
    }

    /// Get the current scroll offset for the focused window
    pub fn get_scroll_offset(&self) -> usize {
        self.focused_window()
            .map(|w| w.scroll_offset)
            .unwrap_or(0)
    }

    /// Search in the focused window's buffer
    pub fn search_in_buffer(&mut self, query: &str) -> Result<Vec<usize>> {
        if let Some(window) = self.focused_window() {
            let buffer = window.buffer.read().unwrap();
            let matches = buffer
                .lines()
                .enumerate()
                .filter(|(_, line)| line.content.contains(query))
                .map(|(idx, _)| idx)
                .collect::<Vec<_>>();
            Ok(matches)
        } else {
            Ok(Vec::new())
        }
    }

    /// Jump to the next search match
    pub fn jump_to_match(&mut self, match_index: usize) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            // For scrollback, we want to show the match near the middle of the screen
            // The offset represents how far from the bottom we are
            let buffer = window.buffer.read().unwrap();
            let buffer_len = buffer.len();

            // Set offset so the match appears near the top of the visible area
            window.scroll_offset = buffer_len.saturating_sub(match_index).saturating_sub(1);
        }
        Ok(())
    }
}

/// Handle keyboard input in scrollback mode
pub fn handle_scrollback_key(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // Exit scrollback
        KeyCode::Esc | KeyCode::Char('q') => {
            app.exit_scrollback()?;
        }

        // Navigation
        KeyCode::Up | KeyCode::Char('k') => {
            app.scroll_up(1)?;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.scroll_down(1)?;
        }
        KeyCode::PageUp => {
            app.scroll_up(20)?;
        }
        KeyCode::PageDown => {
            app.scroll_down(20)?;
        }
        KeyCode::Home | KeyCode::Char('g') => {
            app.scroll_to_top()?;
        }
        KeyCode::End | KeyCode::Char('G') => {
            app.scroll_to_bottom()?;
        }

        // Search
        KeyCode::Char('/') => {
            app.mode = crate::app::InteractionMode::Search;
        }

        _ => {}
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_config::Config;
    use rtail_buffer::CircularBuffer;
    use rtail_core::{SourceId, LogLine};
    use std::sync::{Arc, RwLock};
    use crate::Window;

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
    fn test_scrollback_state_creation() {
        let state = ScrollbackState::new();
        assert_eq!(state.offset, 0);
        assert!(state.search_query.is_none());
        assert!(state.search_matches.is_empty());
        assert_eq!(state.current_match, 0);
    }

    #[test]
    fn test_scrollback_state_reset() {
        let mut state = ScrollbackState::new();
        state.offset = 50;
        state.search_query = Some("test".to_string());
        state.search_matches = vec![1, 2, 3];
        state.current_match = 2;

        state.reset();

        assert_eq!(state.offset, 0);
        assert!(state.search_query.is_none());
        assert!(state.search_matches.is_empty());
        assert_eq!(state.current_match, 0);
    }

    #[test]
    fn test_enter_scrollback() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));

        app.enter_scrollback().unwrap();

        assert_eq!(app.mode, crate::app::InteractionMode::Scrollback);
    }

    #[test]
    fn test_enter_scrollback_no_window() {
        let mut app = App::new(Config::default());

        app.enter_scrollback().unwrap();

        // Should not enter scrollback mode if no windows
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_exit_scrollback() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;
        app.windows[0].scroll_offset = 50;

        app.exit_scrollback().unwrap();

        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
        assert_eq!(app.windows[0].scroll_offset, 0);
    }

    #[test]
    fn test_scroll_up() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        assert_eq!(app.windows[0].scroll_offset, 0);

        app.scroll_up(10).unwrap();
        assert_eq!(app.windows[0].scroll_offset, 10);

        app.scroll_up(5).unwrap();
        assert_eq!(app.windows[0].scroll_offset, 15);
    }

    #[test]
    fn test_scroll_down() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;
        app.windows[0].scroll_offset = 20;

        app.scroll_down(10).unwrap();
        assert_eq!(app.windows[0].scroll_offset, 10);

        app.scroll_down(5).unwrap();
        assert_eq!(app.windows[0].scroll_offset, 5);
    }

    #[test]
    fn test_scroll_down_does_not_go_below_zero() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;
        app.windows[0].scroll_offset = 5;

        app.scroll_down(10).unwrap();
        assert_eq!(app.windows[0].scroll_offset, 0);
    }

    #[test]
    fn test_scroll_up_does_not_exceed_buffer_size() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        app.scroll_up(200).unwrap();

        // Should not exceed buffer size - 1
        assert!(app.windows[0].scroll_offset <= 99);
    }

    #[test]
    fn test_scroll_to_top() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        app.scroll_to_top().unwrap();

        // Top means highest offset (oldest lines)
        assert_eq!(app.windows[0].scroll_offset, 99);
    }

    #[test]
    fn test_scroll_to_bottom() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;
        app.windows[0].scroll_offset = 50;

        app.scroll_to_bottom().unwrap();

        // Bottom means offset 0 (newest lines)
        assert_eq!(app.windows[0].scroll_offset, 0);
    }

    #[test]
    fn test_get_scroll_offset() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;
        app.windows[0].scroll_offset = 42;

        assert_eq!(app.get_scroll_offset(), 42);
    }

    #[test]
    fn test_get_scroll_offset_no_window() {
        let app = App::new(Config::default());
        assert_eq!(app.get_scroll_offset(), 0);
    }

    #[test]
    fn test_search_in_buffer() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        let matches = app.search_in_buffer("line 42").unwrap();

        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], 42);
    }

    #[test]
    fn test_search_in_buffer_multiple_matches() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        // Search for "line 1" which matches "line 1", "line 10", "line 11", etc.
        let matches = app.search_in_buffer("line 1").unwrap();

        // Should match line 1, 10-19, and 100 would be in range but we only have 0-99
        assert!(matches.len() > 1);
        assert!(matches.contains(&1));
        assert!(matches.contains(&10));
    }

    #[test]
    fn test_search_in_buffer_no_matches() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        let matches = app.search_in_buffer("nonexistent").unwrap();

        assert!(matches.is_empty());
    }

    #[test]
    fn test_jump_to_match() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.focus = 0;

        app.jump_to_match(42).unwrap();

        // Offset should be set to show line 42
        // Buffer has 100 lines (0-99), to show line 42 we need offset = 100 - 42 - 1 = 57
        assert_eq!(app.windows[0].scroll_offset, 57);
    }

    #[test]
    fn test_handle_scrollback_up_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Up, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 1);
    }

    #[test]
    fn test_handle_scrollback_down_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.windows[0].scroll_offset = 10;
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Down, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 9);
    }

    #[test]
    fn test_handle_scrollback_pageup_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::PageUp, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 20);
    }

    #[test]
    fn test_handle_scrollback_pagedown_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.windows[0].scroll_offset = 30;
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::PageDown, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 10);
    }

    #[test]
    fn test_handle_scrollback_home_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Home, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 99);
    }

    #[test]
    fn test_handle_scrollback_end_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.windows[0].scroll_offset = 50;
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::End, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 0);
    }

    #[test]
    fn test_handle_scrollback_g_key_goes_to_top() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Char('g'), crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 99);
    }

    #[test]
    fn test_handle_scrollback_capital_g_goes_to_bottom() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.windows[0].scroll_offset = 50;
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Char('G'), crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].scroll_offset, 0);
    }

    #[test]
    fn test_handle_scrollback_slash_enters_search() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Char('/'), crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.mode, crate::app::InteractionMode::Search);
    }

    #[test]
    fn test_handle_scrollback_esc_exits() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;
        app.windows[0].scroll_offset = 50;

        let key = KeyEvent::new(KeyCode::Esc, crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
        assert_eq!(app.windows[0].scroll_offset, 0);
    }

    #[test]
    fn test_handle_scrollback_q_exits() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window_with_lines("Test", 100));
        app.mode = crate::app::InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Char('q'), crossterm::event::KeyModifiers::empty());
        handle_scrollback_key(&mut app, key).unwrap();

        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }
}
