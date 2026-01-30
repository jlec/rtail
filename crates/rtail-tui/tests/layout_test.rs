use rtail_tui::layout::{Layout, WindowPosition};
use rtail_tui::Result;

#[test]
fn test_layout_single_window() -> Result<()> {
    let layout = Layout::new(1, 80, 24);
    let positions = layout.calculate();

    assert_eq!(positions.len(), 1);

    // Single window gets full height minus status line
    let pos = &positions[0];
    assert_eq!(pos.width, 80);
    assert!(pos.height >= 22); // 24 - status line - split line
    assert_eq!(pos.x, 0);
    assert_eq!(pos.y, 1); // After status line

    Ok(())
}

#[test]
fn test_layout_multiple_windows() -> Result<()> {
    let layout = Layout::new(3, 80, 24);
    let positions = layout.calculate();

    assert_eq!(positions.len(), 3);

    // Each window should have roughly equal height
    for pos in &positions {
        assert_eq!(pos.width, 80);
        assert!(pos.height >= 5); // Minimum reasonable height
        assert!(pos.height <= 10); // Max for 3 windows in 24 lines
    }

    Ok(())
}

#[test]
fn test_layout_y_positions_non_overlapping() -> Result<()> {
    let layout = Layout::new(3, 80, 24);
    let positions = layout.calculate();

    // Windows should not overlap
    let mut last_y_end = 0;
    for pos in &positions {
        assert!(pos.y >= last_y_end, "Window overlaps with previous");
        last_y_end = pos.y + pos.height + 1; // +1 for split line
    }

    Ok(())
}

#[test]
fn test_window_position_creation() -> Result<()> {
    let pos = WindowPosition {
        x: 0,
        y: 10,
        width: 80,
        height: 5,
    };

    assert_eq!(pos.x, 0);
    assert_eq!(pos.y, 10);
    assert_eq!(pos.width, 80);
    assert_eq!(pos.height, 5);

    Ok(())
}

#[test]
fn test_layout_respects_terminal_size() -> Result<()> {
    let layout = Layout::new(2, 100, 30);
    let positions = layout.calculate();

    for pos in &positions {
        assert!(pos.x + pos.width <= 100, "Window exceeds terminal width");
        assert!(pos.y + pos.height <= 30, "Window exceeds terminal height");
    }

    Ok(())
}
