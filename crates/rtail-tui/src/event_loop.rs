//! Event loop for the TUI application

use crate::{App, Result};
use crossterm::event::{self, Event};
use std::time::Duration;

/// Configuration for the event loop
#[derive(Debug, Clone)]
pub struct EventLoopConfig {
    /// Target frame rate (FPS)
    pub target_fps: u32,

    /// Timeout for event polling in milliseconds
    pub poll_timeout_ms: u64,

    /// Whether to use dirty tracking for rendering
    pub dirty_tracking: bool,
}

impl Default for EventLoopConfig {
    fn default() -> Self {
        Self {
            target_fps: 60,
            poll_timeout_ms: 16, // ~60 FPS
            dirty_tracking: true,
        }
    }
}

impl EventLoopConfig {
    /// Create a new event loop configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the target FPS
    pub fn with_fps(mut self, fps: u32) -> Self {
        self.target_fps = fps;
        self.poll_timeout_ms = 1000 / fps as u64;
        self
    }

    /// Enable or disable dirty tracking
    pub fn with_dirty_tracking(mut self, enabled: bool) -> Self {
        self.dirty_tracking = enabled;
        self
    }

    /// Get the frame duration in milliseconds
    pub fn frame_duration_ms(&self) -> u64 {
        1000 / self.target_fps as u64
    }

    /// Get the poll timeout duration
    pub fn poll_timeout(&self) -> Duration {
        Duration::from_millis(self.poll_timeout_ms)
    }
}

/// Event loop state
#[derive(Debug)]
pub struct EventLoop {
    /// Configuration
    pub config: EventLoopConfig,

    /// Whether the app state is dirty (needs redraw)
    pub dirty: bool,

    /// Frame counter for debugging
    pub frame_count: u64,
}

impl EventLoop {
    /// Create a new event loop with default configuration
    pub fn new() -> Self {
        Self {
            config: EventLoopConfig::default(),
            dirty: true, // Start dirty to trigger initial render
            frame_count: 0,
        }
    }

    /// Create a new event loop with custom configuration
    pub fn with_config(config: EventLoopConfig) -> Self {
        Self {
            config,
            dirty: true,
            frame_count: 0,
        }
    }

    /// Mark the app as dirty (needs redraw)
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Mark the app as clean (no redraw needed)
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    /// Check if the app is dirty
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Poll for events with timeout
    pub fn poll_event(&self) -> Result<Option<Event>> {
        if event::poll(self.config.poll_timeout())? {
            Ok(Some(event::read()?))
        } else {
            Ok(None)
        }
    }

    /// Process a single event
    pub fn process_event(&mut self, app: &mut App, event: Event) -> Result<()> {
        match event {
            Event::Key(key_event) => {
                crate::input::handle_key(app, key_event)?;
                self.mark_dirty();
            }
            Event::Resize(_, _) => {
                self.mark_dirty();
            }
            _ => {}
        }
        Ok(())
    }

    /// Increment frame counter
    pub fn tick(&mut self) {
        self.frame_count += 1;
    }

    /// Get the current frame rate based on frame count and elapsed time
    pub fn calculate_fps(&self, elapsed_secs: f64) -> f64 {
        if elapsed_secs > 0.0 {
            self.frame_count as f64 / elapsed_secs
        } else {
            0.0
        }
    }
}

impl Default for EventLoop {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;

    #[test]
    fn test_event_loop_config_default() {
        let config = EventLoopConfig::default();
        assert_eq!(config.target_fps, 60);
        assert_eq!(config.poll_timeout_ms, 16);
        assert!(config.dirty_tracking);
    }

    #[test]
    fn test_event_loop_config_with_fps() {
        let config = EventLoopConfig::new().with_fps(30);
        assert_eq!(config.target_fps, 30);
        assert_eq!(config.poll_timeout_ms, 33);
    }

    #[test]
    fn test_event_loop_config_with_dirty_tracking() {
        let config = EventLoopConfig::new().with_dirty_tracking(false);
        assert!(!config.dirty_tracking);
    }

    #[test]
    fn test_event_loop_config_frame_duration() {
        let config = EventLoopConfig::new().with_fps(60);
        assert_eq!(config.frame_duration_ms(), 16);

        let config = EventLoopConfig::new().with_fps(30);
        assert_eq!(config.frame_duration_ms(), 33);
    }

    #[test]
    fn test_event_loop_config_poll_timeout() {
        let config = EventLoopConfig::new().with_fps(60);
        assert_eq!(config.poll_timeout(), Duration::from_millis(16));
    }

    #[test]
    fn test_event_loop_creation() {
        let event_loop = EventLoop::new();
        assert_eq!(event_loop.config.target_fps, 60);
        assert!(event_loop.dirty);
        assert_eq!(event_loop.frame_count, 0);
    }

    #[test]
    fn test_event_loop_with_config() {
        let config = EventLoopConfig::new().with_fps(30);
        let event_loop = EventLoop::with_config(config);
        assert_eq!(event_loop.config.target_fps, 30);
        assert!(event_loop.dirty);
    }

    #[test]
    fn test_event_loop_mark_dirty() {
        let mut event_loop = EventLoop::new();
        event_loop.dirty = false;

        event_loop.mark_dirty();
        assert!(event_loop.dirty);
    }

    #[test]
    fn test_event_loop_mark_clean() {
        let mut event_loop = EventLoop::new();
        event_loop.dirty = true;

        event_loop.mark_clean();
        assert!(!event_loop.dirty);
    }

    #[test]
    fn test_event_loop_is_dirty() {
        let mut event_loop = EventLoop::new();
        assert!(event_loop.is_dirty());

        event_loop.mark_clean();
        assert!(!event_loop.is_dirty());

        event_loop.mark_dirty();
        assert!(event_loop.is_dirty());
    }

    #[test]
    fn test_event_loop_tick() {
        let mut event_loop = EventLoop::new();
        assert_eq!(event_loop.frame_count, 0);

        event_loop.tick();
        assert_eq!(event_loop.frame_count, 1);

        event_loop.tick();
        assert_eq!(event_loop.frame_count, 2);
    }

    #[test]
    fn test_event_loop_calculate_fps() {
        let mut event_loop = EventLoop::new();
        event_loop.frame_count = 60;

        let fps = event_loop.calculate_fps(1.0);
        assert_eq!(fps, 60.0);

        let fps = event_loop.calculate_fps(2.0);
        assert_eq!(fps, 30.0);
    }

    #[test]
    fn test_event_loop_calculate_fps_zero_time() {
        let event_loop = EventLoop::new();
        let fps = event_loop.calculate_fps(0.0);
        assert_eq!(fps, 0.0);
    }

    #[test]
    fn test_process_event_marks_dirty() {
        use rtail_config::Config;
        use crossterm::event::{KeyCode, KeyModifiers};

        let mut event_loop = EventLoop::new();
        let mut app = App::new(Config::default());

        event_loop.mark_clean();
        assert!(!event_loop.is_dirty());

        let key_event = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::empty());
        event_loop.process_event(&mut app, Event::Key(key_event)).unwrap();

        assert!(event_loop.is_dirty());
    }

    #[test]
    fn test_process_resize_event_marks_dirty() {
        use rtail_config::Config;

        let mut event_loop = EventLoop::new();
        let mut app = App::new(Config::default());

        event_loop.mark_clean();
        assert!(!event_loop.is_dirty());

        event_loop.process_event(&mut app, Event::Resize(80, 24)).unwrap();

        assert!(event_loop.is_dirty());
    }
}
