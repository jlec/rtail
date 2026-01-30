use rtail_config::Config;
use crate::window::Window;

/// Interaction modes for the TUI
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractionMode {
    /// Normal viewing mode
    Normal,
    /// Adding a new window (prompting for file path)
    AddWindow,
    /// Deleting a window (confirmation)
    DeleteWindow,
    /// Swapping windows (selecting target)
    SwapWindow,
    /// Scrollback mode (viewing buffer history)
    Scrollback,
    /// Search mode (entering search query)
    Search,
}

/// Main TUI application state
pub struct App {
    /// All windows being displayed
    pub windows: Vec<Window>,

    /// Application configuration
    pub config: Config,

    /// Whether the application should quit
    pub should_quit: bool,

    /// Which window currently has focus
    pub focus: usize,

    /// Current interaction mode
    pub mode: InteractionMode,

    /// Whether all windows are paused
    pub all_paused: bool,
}

impl App {
    /// Create a new application with the given configuration
    pub fn new(config: Config) -> Self {
        Self {
            windows: Vec::new(),
            config,
            should_quit: false,
            focus: 0,
            mode: InteractionMode::Normal,
            all_paused: false,
        }
    }

    /// Signal that the application should quit
    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    /// Add a new window to the application
    pub fn add_window(&mut self, window: Window) {
        self.windows.push(window);
    }

    /// Get the currently focused window, if any
    pub fn focused_window(&self) -> Option<&Window> {
        self.windows.get(self.focus)
    }

    /// Get the currently focused window mutably, if any
    pub fn focused_window_mut(&mut self) -> Option<&mut Window> {
        self.windows.get_mut(self.focus)
    }

    /// Pause all windows
    pub fn pause_all(&mut self) {
        self.all_paused = true;
        for window in &mut self.windows {
            window.paused = true;
        }
    }

    /// Resume all windows
    pub fn resume_all(&mut self) {
        self.all_paused = false;
        for window in &mut self.windows {
            window.paused = false;
        }
    }

    /// Toggle pause state for all windows
    pub fn toggle_pause_all(&mut self) {
        if self.all_paused {
            self.resume_all();
        } else {
            self.pause_all();
        }
    }

    /// Pause the currently focused window
    pub fn pause_focused(&mut self) {
        if let Some(window) = self.focused_window_mut() {
            window.paused = true;
        }
    }

    /// Resume the currently focused window
    pub fn resume_focused(&mut self) {
        if let Some(window) = self.focused_window_mut() {
            window.paused = false;
        }
    }

    /// Toggle pause state for the currently focused window
    pub fn toggle_pause_focused(&mut self) {
        if let Some(window) = self.focused_window_mut() {
            window.paused = !window.paused;
        }
    }

    /// Check if the currently focused window is paused
    pub fn is_focused_paused(&self) -> bool {
        self.focused_window()
            .map(|w| w.paused)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_buffer::CircularBuffer;
    use rtail_core::SourceId;
    use std::sync::{Arc, RwLock};

    fn create_test_window(label: &str) -> Window {
        let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
        Window::new(SourceId::new(), label.to_string(), buffer)
    }

    #[test]
    fn test_app_initialization() {
        let config = Config::default();
        let app = App::new(config);

        assert!(app.windows.is_empty());
        assert!(!app.should_quit);
        assert_eq!(app.focus, 0);
        assert_eq!(app.mode, InteractionMode::Normal);
        assert!(!app.all_paused);
    }

    #[test]
    fn test_quit() {
        let mut app = App::new(Config::default());
        assert!(!app.should_quit);

        app.quit();
        assert!(app.should_quit);
    }

    #[test]
    fn test_pause_all() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.add_window(create_test_window("Window 3"));

        assert!(!app.all_paused);
        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);
        assert!(!app.windows[2].paused);

        app.pause_all();

        assert!(app.all_paused);
        assert!(app.windows[0].paused);
        assert!(app.windows[1].paused);
        assert!(app.windows[2].paused);
    }

    #[test]
    fn test_resume_all() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));

        app.pause_all();
        assert!(app.all_paused);
        assert!(app.windows[0].paused);
        assert!(app.windows[1].paused);

        app.resume_all();

        assert!(!app.all_paused);
        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);
    }

    #[test]
    fn test_toggle_pause_all() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));

        assert!(!app.all_paused);

        app.toggle_pause_all();
        assert!(app.all_paused);
        assert!(app.windows[0].paused);
        assert!(app.windows[1].paused);

        app.toggle_pause_all();
        assert!(!app.all_paused);
        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);
    }

    #[test]
    fn test_pause_focused() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 1;

        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);

        app.pause_focused();

        assert!(!app.windows[0].paused);
        assert!(app.windows[1].paused);
    }

    #[test]
    fn test_resume_focused() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;

        app.windows[0].paused = true;
        app.windows[1].paused = true;

        app.resume_focused();

        assert!(!app.windows[0].paused);
        assert!(app.windows[1].paused);
    }

    #[test]
    fn test_toggle_pause_focused() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;

        assert!(!app.windows[0].paused);

        app.toggle_pause_focused();
        assert!(app.windows[0].paused);

        app.toggle_pause_focused();
        assert!(!app.windows[0].paused);
    }

    #[test]
    fn test_is_focused_paused() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;

        assert!(!app.is_focused_paused());

        app.windows[0].paused = true;
        assert!(app.is_focused_paused());
    }

    #[test]
    fn test_pause_focused_no_windows() {
        let mut app = App::new(Config::default());
        // Should not panic when no windows exist
        app.pause_focused();
        app.resume_focused();
        app.toggle_pause_focused();
    }

    #[test]
    fn test_is_focused_paused_no_windows() {
        let app = App::new(Config::default());
        assert!(!app.is_focused_paused());
    }
}
