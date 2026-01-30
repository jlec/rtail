//! Window management operations

use crate::{App, Result, Window};
use crossterm::event::{KeyCode, KeyEvent};
use rtail_core::SourceId;
use rtail_buffer::CircularBuffer;
use std::sync::{Arc, RwLock};

/// State for window management operations
#[derive(Debug, Clone)]
pub struct WindowManagementState {
    /// Window index selected for swap operation
    pub swap_target: Option<usize>,

    /// Confirmation message for delete operation
    pub delete_pending: bool,
}

impl WindowManagementState {
    /// Create a new window management state
    pub fn new() -> Self {
        Self {
            swap_target: None,
            delete_pending: false,
        }
    }

    /// Reset the state
    pub fn reset(&mut self) {
        self.swap_target = None;
        self.delete_pending = false;
    }
}

impl Default for WindowManagementState {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Add a new window with the given source
    pub fn add_new_window(&mut self, label: String, buffer: Arc<RwLock<CircularBuffer>>) -> Result<()> {
        let window = Window::new(SourceId::new(), label, buffer);
        self.windows.push(window);
        Ok(())
    }

    /// Delete the currently focused window
    pub fn delete_focused_window(&mut self) -> Result<()> {
        if self.focus < self.windows.len() {
            self.windows.remove(self.focus);

            // Adjust focus if necessary
            if self.focus >= self.windows.len() && !self.windows.is_empty() {
                self.focus = self.windows.len() - 1;
            }
        }
        Ok(())
    }

    /// Delete a window by index
    pub fn delete_window(&mut self, index: usize) -> Result<()> {
        if index < self.windows.len() {
            self.windows.remove(index);

            // Adjust focus if necessary
            if self.focus >= self.windows.len() && !self.windows.is_empty() {
                self.focus = self.windows.len() - 1;
            }
        }
        Ok(())
    }

    /// Swap two windows by index
    pub fn swap_windows(&mut self, a: usize, b: usize) -> Result<()> {
        if a < self.windows.len() && b < self.windows.len() && a != b {
            self.windows.swap(a, b);
        }
        Ok(())
    }

    /// Swap the focused window with another by index
    pub fn swap_focused_with(&mut self, target: usize) -> Result<()> {
        if target < self.windows.len() && target != self.focus {
            self.windows.swap(self.focus, target);
        }
        Ok(())
    }

    /// Toggle visibility of the focused window
    pub fn toggle_focused_visibility(&mut self) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            window.visible = !window.visible;
        }
        Ok(())
    }

    /// Hide the focused window
    pub fn hide_focused_window(&mut self) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            window.visible = false;
        }
        Ok(())
    }

    /// Show the focused window
    pub fn show_focused_window(&mut self) -> Result<()> {
        if let Some(window) = self.focused_window_mut() {
            window.visible = true;
        }
        Ok(())
    }

    /// Show all windows
    pub fn show_all_windows(&mut self) -> Result<()> {
        for window in &mut self.windows {
            window.visible = true;
        }
        Ok(())
    }

    /// Hide all windows
    pub fn hide_all_windows(&mut self) -> Result<()> {
        for window in &mut self.windows {
            window.visible = false;
        }
        Ok(())
    }

    /// Get the number of visible windows
    pub fn visible_window_count(&self) -> usize {
        self.windows.iter().filter(|w| w.visible).count()
    }
}

/// Handle keyboard input in delete window mode
pub fn handle_delete_window_key(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // Confirm deletion
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
            app.delete_focused_window()?;
            app.mode = crate::app::InteractionMode::Normal;
        }

        // Cancel deletion
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            app.mode = crate::app::InteractionMode::Normal;
        }

        _ => {}
    }

    Ok(())
}

/// Handle keyboard input in swap window mode
pub fn handle_swap_window_key(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // Select target with number keys
        KeyCode::Char('0') => {
            app.swap_focused_with(0)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('1') => {
            app.swap_focused_with(1)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('2') => {
            app.swap_focused_with(2)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('3') => {
            app.swap_focused_with(3)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('4') => {
            app.swap_focused_with(4)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('5') => {
            app.swap_focused_with(5)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('6') => {
            app.swap_focused_with(6)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('7') => {
            app.swap_focused_with(7)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('8') => {
            app.swap_focused_with(8)?;
            app.mode = crate::app::InteractionMode::Normal;
        }
        KeyCode::Char('9') => {
            app.swap_focused_with(9)?;
            app.mode = crate::app::InteractionMode::Normal;
        }

        // Cancel swap
        KeyCode::Esc => {
            app.mode = crate::app::InteractionMode::Normal;
        }

        _ => {}
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_config::Config;

    fn create_test_window(label: &str) -> Window {
        let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
        Window::new(SourceId::new(), label.to_string(), buffer)
    }

    #[test]
    fn test_window_management_state_creation() {
        let state = WindowManagementState::new();
        assert!(state.swap_target.is_none());
        assert!(!state.delete_pending);
    }

    #[test]
    fn test_window_management_state_reset() {
        let mut state = WindowManagementState::new();
        state.swap_target = Some(2);
        state.delete_pending = true;

        state.reset();

        assert!(state.swap_target.is_none());
        assert!(!state.delete_pending);
    }

    #[test]
    fn test_add_new_window() {
        let mut app = App::new(Config::default());
        assert_eq!(app.windows.len(), 0);

        let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
        app.add_new_window("Test Window".to_string(), buffer).unwrap();

        assert_eq!(app.windows.len(), 1);
        assert_eq!(app.windows[0].label, "Test Window");
    }

    #[test]
    fn test_delete_focused_window() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));
        app.focus = 1;

        app.delete_focused_window().unwrap();

        assert_eq!(app.windows.len(), 2);
        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 3");
    }

    #[test]
    fn test_delete_focused_window_adjusts_focus() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));
        app.focus = 2; // Focus on last window

        app.delete_focused_window().unwrap();

        assert_eq!(app.windows.len(), 2);
        assert_eq!(app.focus, 1); // Focus should move to new last window
    }

    #[test]
    fn test_delete_window_by_index() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));

        app.delete_window(1).unwrap();

        assert_eq!(app.windows.len(), 2);
        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 3");
    }

    #[test]
    fn test_delete_window_out_of_bounds() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));

        app.delete_window(5).unwrap();

        // Should not crash, window count unchanged
        assert_eq!(app.windows.len(), 1);
    }

    #[test]
    fn test_swap_windows() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));

        app.swap_windows(0, 2).unwrap();

        assert_eq!(app.windows[0].label, "Window 3");
        assert_eq!(app.windows[1].label, "Window 2");
        assert_eq!(app.windows[2].label, "Window 1");
    }

    #[test]
    fn test_swap_windows_same_index() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));

        app.swap_windows(1, 1).unwrap();

        // Should not change anything
        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 2");
    }

    #[test]
    fn test_swap_windows_out_of_bounds() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));

        app.swap_windows(0, 5).unwrap();

        // Should not crash or change anything
        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 2");
    }

    #[test]
    fn test_swap_focused_with() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));
        app.focus = 0;

        app.swap_focused_with(2).unwrap();

        assert_eq!(app.windows[0].label, "Window 3");
        assert_eq!(app.windows[1].label, "Window 2");
        assert_eq!(app.windows[2].label, "Window 1");
    }

    #[test]
    fn test_swap_focused_with_self() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 1;

        app.swap_focused_with(1).unwrap();

        // Should not change anything
        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 2");
    }

    #[test]
    fn test_toggle_focused_visibility() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;

        assert!(app.windows[0].visible);

        app.toggle_focused_visibility().unwrap();
        assert!(!app.windows[0].visible);

        app.toggle_focused_visibility().unwrap();
        assert!(app.windows[0].visible);
    }

    #[test]
    fn test_hide_focused_window() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;

        assert!(app.windows[0].visible);

        app.hide_focused_window().unwrap();
        assert!(!app.windows[0].visible);
    }

    #[test]
    fn test_show_focused_window() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;
        app.windows[0].visible = false;

        app.show_focused_window().unwrap();
        assert!(app.windows[0].visible);
    }

    #[test]
    fn test_show_all_windows() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));

        app.windows[0].visible = false;
        app.windows[1].visible = false;
        app.windows[2].visible = false;

        app.show_all_windows().unwrap();

        assert!(app.windows[0].visible);
        assert!(app.windows[1].visible);
        assert!(app.windows[2].visible);
    }

    #[test]
    fn test_hide_all_windows() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));

        app.hide_all_windows().unwrap();

        assert!(!app.windows[0].visible);
        assert!(!app.windows[1].visible);
        assert!(!app.windows[2].visible);
    }

    #[test]
    fn test_visible_window_count() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));

        assert_eq!(app.visible_window_count(), 3);

        app.windows[1].visible = false;
        assert_eq!(app.visible_window_count(), 2);

        app.windows[0].visible = false;
        app.windows[2].visible = false;
        assert_eq!(app.visible_window_count(), 0);
    }

    #[test]
    fn test_handle_delete_window_y_confirms() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::DeleteWindow;

        let key = KeyEvent::new(KeyCode::Char('y'), crossterm::event::KeyModifiers::empty());
        handle_delete_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows.len(), 1);
        assert_eq!(app.windows[0].label, "Window 2");
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_delete_window_capital_y_confirms() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::DeleteWindow;

        let key = KeyEvent::new(KeyCode::Char('Y'), crossterm::event::KeyModifiers::empty());
        handle_delete_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows.len(), 1);
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_delete_window_enter_confirms() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::DeleteWindow;

        let key = KeyEvent::new(KeyCode::Enter, crossterm::event::KeyModifiers::empty());
        handle_delete_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows.len(), 1);
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_delete_window_n_cancels() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::DeleteWindow;

        let key = KeyEvent::new(KeyCode::Char('n'), crossterm::event::KeyModifiers::empty());
        handle_delete_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows.len(), 2);
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_delete_window_esc_cancels() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::DeleteWindow;

        let key = KeyEvent::new(KeyCode::Esc, crossterm::event::KeyModifiers::empty());
        handle_delete_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows.len(), 2);
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_swap_window_number_key() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::SwapWindow;

        let key = KeyEvent::new(KeyCode::Char('2'), crossterm::event::KeyModifiers::empty());
        handle_swap_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].label, "Window 3");
        assert_eq!(app.windows[2].label, "Window 1");
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_swap_window_esc_cancels() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::SwapWindow;

        let key = KeyEvent::new(KeyCode::Esc, crossterm::event::KeyModifiers::empty());
        handle_swap_window_key(&mut app, key).unwrap();

        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 2");
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }

    #[test]
    fn test_handle_swap_window_out_of_range() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;
        app.mode = crate::app::InteractionMode::SwapWindow;

        let key = KeyEvent::new(KeyCode::Char('5'), crossterm::event::KeyModifiers::empty());
        handle_swap_window_key(&mut app, key).unwrap();

        // Should not swap, but should exit mode
        assert_eq!(app.windows[0].label, "Window 1");
        assert_eq!(app.windows[1].label, "Window 2");
        assert_eq!(app.mode, crate::app::InteractionMode::Normal);
    }
}
