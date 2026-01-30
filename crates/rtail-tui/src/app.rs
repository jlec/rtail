use rtail_config::Config;
use crate::window::Window;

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
}

impl App {
    /// Create a new application with the given configuration
    pub fn new(config: Config) -> Self {
        Self {
            windows: Vec::new(),
            config,
            should_quit: false,
            focus: 0,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_initialization() {
        let config = Config::default();
        let app = App::new(config);

        assert!(app.windows.is_empty());
        assert!(!app.should_quit);
        assert_eq!(app.focus, 0);
    }

    #[test]
    fn test_quit() {
        let mut app = App::new(Config::default());
        assert!(!app.should_quit);

        app.quit();
        assert!(app.should_quit);
    }
}
