use rtail_core::SourceId;
use rtail_buffer::SharedBuffer;

/// Represents a single window in the TUI
pub struct Window {
    /// Unique identifier for this window's source
    pub source_id: SourceId,

    /// Display label for this window
    pub label: String,

    /// Buffer containing log lines
    pub buffer: SharedBuffer,

    /// Current scroll offset (for scrollback mode)
    pub scroll_offset: usize,

    /// Whether auto-scroll is enabled
    pub auto_scroll: bool,

    /// Whether this window is visible
    pub visible: bool,

    /// Whether this window is paused (not accepting new lines)
    pub paused: bool,
}

impl Window {
    /// Create a new window
    pub fn new(source_id: SourceId, label: String, buffer: SharedBuffer) -> Self {
        Self {
            source_id,
            label,
            buffer,
            scroll_offset: 0,
            auto_scroll: true,
            visible: true,
            paused: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_buffer::CircularBuffer;
    use std::sync::{Arc, RwLock};

    #[test]
    fn test_window_creation() {
        let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
        let window = Window::new(
            SourceId::new(),
            "Test".to_string(),
            buffer
        );

        assert_eq!(window.label, "Test");
        assert_eq!(window.scroll_offset, 0);
        assert!(window.auto_scroll);
        assert!(window.visible);
        assert!(!window.paused);
    }
}
