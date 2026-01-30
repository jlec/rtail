//! Basic TUI example showing window rendering with sample data
//!
//! Run with: cargo run --example basic_tui

use chrono::Utc;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use rtail_buffer::CircularBuffer;
use rtail_config::Config;
use rtail_core::{LogLine, SourceId};
use rtail_tui::{App, Window};
use std::borrow::Cow;
use std::io;
use std::sync::{Arc, RwLock};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let config = Config::default();
    let mut app = App::new(config);

    // Create sample buffer with data
    let mut buffer = CircularBuffer::new();
    for i in 1..=50 {
        buffer.push(LogLine {
            timestamp: Utc::now(),
            source_id: SourceId::new(),
            content: Cow::Owned(format!("[INFO] Sample log line {}", i)),
            raw_bytes: None,
        });
    }

    // Add a window
    let window = Window::new(
        SourceId::new(),
        "/var/log/sample.log".to_string(),
        Arc::new(RwLock::new(buffer)),
    );
    app.add_window(window);

    // Run the TUI
    run_tui(&mut terminal, &mut app)?;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    println!("TUI exited successfully");

    Ok(())
}

fn run_tui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        // Render
        terminal.draw(|frame| {
            if let Err(e) = rtail_tui::render::render(frame, app) {
                eprintln!("Render error: {}", e);
            }
        })?;

        // Handle input (with timeout for responsive rendering)
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') => {
                        app.quit();
                    }
                    KeyCode::Down => {
                        if app.focus < app.windows.len().saturating_sub(1) {
                            app.focus += 1;
                        }
                    }
                    KeyCode::Up => {
                        if app.focus > 0 {
                            app.focus -= 1;
                        }
                    }
                    _ => {}
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}
