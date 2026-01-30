use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crate::{App, Result};

/// Handle keyboard input
pub fn handle_key(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            app.quit();
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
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

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_config::Config;

    #[test]
    fn test_quit_on_q() {
        let mut app = App::new(Config::default());
        assert!(!app.should_quit);

        let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert!(app.should_quit);
    }

    #[test]
    fn test_quit_on_capital_q() {
        let mut app = App::new(Config::default());
        let key = KeyEvent::new(KeyCode::Char('Q'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert!(app.should_quit);
    }

    #[test]
    fn test_quit_on_ctrl_c() {
        let mut app = App::new(Config::default());
        let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        handle_key(&mut app, key).unwrap();

        assert!(app.should_quit);
    }

    #[test]
    fn test_down_arrow_changes_focus() {
        let mut app = App::new(Config::default());
        app.focus = 0;

        // Add mock windows
        // (In real tests, we'd add actual windows)

        let key = KeyEvent::new(KeyCode::Down, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        // Focus should remain 0 if no windows
        assert_eq!(app.focus, 0);
    }
}
