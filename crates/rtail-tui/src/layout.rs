/// Position and dimensions for a window
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPosition {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

/// Calculates window layout based on number of windows and terminal size
pub struct Layout {
    num_windows: usize,
    terminal_width: u16,
    terminal_height: u16,
}

impl Layout {
    /// Create a new layout calculator
    pub fn new(num_windows: usize, terminal_width: u16, terminal_height: u16) -> Self {
        Self {
            num_windows,
            terminal_width,
            terminal_height,
        }
    }

    /// Calculate positions for all windows
    pub fn calculate(&self) -> Vec<WindowPosition> {
        if self.num_windows == 0 {
            return Vec::new();
        }

        let mut positions = Vec::with_capacity(self.num_windows);

        // Reserve space for status lines and split lines
        // Each window needs: 1 status line + data area + 1 split line (except last)
        let num_split_lines = if self.num_windows > 1 {
            self.num_windows - 1
        } else {
            0
        };

        let total_status_lines = self.num_windows;
        let available_height = self.terminal_height
            .saturating_sub(total_status_lines as u16)
            .saturating_sub(num_split_lines as u16);

        let base_height = available_height / self.num_windows as u16;
        let remainder = available_height % self.num_windows as u16;

        let mut current_y = 0;

        for i in 0..self.num_windows {
            // Status line (reserved space)
            current_y += 1;

            // Data window height (distribute remainder across first windows)
            let data_height = if i < remainder as usize {
                base_height + 1
            } else {
                base_height
            };

            positions.push(WindowPosition {
                x: 0,
                y: current_y,
                width: self.terminal_width,
                height: data_height,
            });

            current_y += data_height;

            // Split line (except for last window)
            if i < self.num_windows - 1 {
                current_y += 1;
            }
        }

        positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layout_single_window() {
        let layout = Layout::new(1, 80, 24);
        let positions = layout.calculate();

        assert_eq!(positions.len(), 1);
        assert_eq!(positions[0].width, 80);
        assert_eq!(positions[0].x, 0);
        assert_eq!(positions[0].y, 1); // After status line
    }

    #[test]
    fn test_layout_multiple_windows() {
        let layout = Layout::new(3, 80, 24);
        let positions = layout.calculate();

        assert_eq!(positions.len(), 3);

        // Check all windows have same width
        for pos in &positions {
            assert_eq!(pos.width, 80);
        }
    }

    #[test]
    fn test_layout_no_overlap() {
        let layout = Layout::new(3, 80, 24);
        let positions = layout.calculate();

        let mut last_y_end = 0u16;
        for pos in &positions {
            assert!(pos.y >= last_y_end);
            last_y_end = pos.y + pos.height + 1;
        }
    }

    #[test]
    fn test_layout_zero_windows() {
        let layout = Layout::new(0, 80, 24);
        let positions = layout.calculate();

        assert!(positions.is_empty());
    }
}
