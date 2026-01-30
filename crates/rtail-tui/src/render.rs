use crate::{App, Result};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

/// Render the application UI
pub fn render(frame: &mut Frame, app: &App) -> Result<()> {
    let area = frame.area();

    if app.windows.is_empty() {
        render_empty_state(frame, area);
        return Ok(());
    }

    // Calculate layout
    let layout = crate::layout::Layout::new(
        app.windows.len(),
        area.width,
        area.height,
    );
    let positions = layout.calculate();

    // Render each window
    for (i, (window, pos)) in app.windows.iter().zip(positions.iter()).enumerate() {
        let is_focused = i == app.focus;

        // Render status line
        let status_area = Rect {
            x: pos.x,
            y: pos.y.saturating_sub(1),
            width: pos.width,
            height: 1,
        };
        render_status_line(frame, status_area, window, is_focused);

        // Render data window
        let data_area = Rect {
            x: pos.x,
            y: pos.y,
            width: pos.width,
            height: pos.height,
        };
        render_window_data(frame, data_area, window, is_focused);
    }

    Ok(())
}

fn render_empty_state(frame: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(""),
        Line::from("No windows open"),
        Line::from(""),
        Line::from("Press 'q' to quit"),
    ];

    let paragraph = Paragraph::new(text)
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(paragraph, area);
}

fn render_status_line(
    frame: &mut Frame,
    area: Rect,
    window: &crate::Window,
    is_focused: bool,
) {
    let buffer = window.buffer.read().unwrap();
    let line_count = buffer.len();
    let byte_count = buffer.stats().byte_count;

    let status_text = format!(
        " {} | {} lines | {} bytes ",
        window.label,
        line_count,
        format_bytes(byte_count)
    );

    let style = if is_focused {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::White)
            .bg(Color::DarkGray)
    };

    let paragraph = Paragraph::new(status_text).style(style);
    frame.render_widget(paragraph, area);
}

fn render_window_data(
    frame: &mut Frame,
    area: Rect,
    window: &crate::Window,
    is_focused: bool,
) {
    let buffer = window.buffer.read().unwrap();

    // Get visible lines
    let total_lines = buffer.len();
    let visible_lines = area.height as usize;
    let start_idx = total_lines.saturating_sub(visible_lines);

    let lines: Vec<Line> = buffer
        .lines()
        .skip(start_idx)
        .take(visible_lines)
        .map(|log_line| {
            Line::from(log_line.content.to_string())
        })
        .collect();

    let border_style = if is_focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::Gray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style);

    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, area);
}

fn format_bytes(bytes: usize) -> String {
    const KB: usize = 1024;
    const MB: usize = KB * 1024;
    const GB: usize = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
        assert_eq!(format_bytes(1048576), "1.00 MB");
        assert_eq!(format_bytes(1073741824), "1.00 GB");
    }
}
