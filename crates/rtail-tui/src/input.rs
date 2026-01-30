use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crate::{App, Result, app::InteractionMode};

/// Handle keyboard input
pub fn handle_key(app: &mut App, key: KeyEvent) -> Result<()> {
    // Handle mode-specific keys first
    match app.mode {
        InteractionMode::Normal => handle_normal_mode(app, key)?,
        InteractionMode::AddWindow => handle_add_window_mode(app, key)?,
        InteractionMode::DeleteWindow => handle_delete_window_mode(app, key)?,
        InteractionMode::SwapWindow => handle_swap_window_mode(app, key)?,
        InteractionMode::Scrollback => handle_scrollback_mode(app, key)?,
        InteractionMode::Search => handle_search_mode(app, key)?,
    }

    Ok(())
}

/// Handle keys in normal viewing mode
fn handle_normal_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        // Quit
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            app.quit();
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.quit();
        }

        // Focus navigation
        KeyCode::Down | KeyCode::Char('j') => {
            if app.focus < app.windows.len().saturating_sub(1) {
                app.focus += 1;
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if app.focus > 0 {
                app.focus -= 1;
            }
        }

        // Pause/Resume
        KeyCode::Char('p') => {
            app.toggle_pause_focused();
        }
        KeyCode::Char('P') => {
            app.toggle_pause_all();
        }

        // Mode transitions
        KeyCode::Char('a') => {
            app.mode = InteractionMode::AddWindow;
        }
        KeyCode::Char('d') => {
            if !app.windows.is_empty() {
                app.mode = InteractionMode::DeleteWindow;
            }
        }
        KeyCode::Char('s') => {
            if app.windows.len() >= 2 {
                app.mode = InteractionMode::SwapWindow;
            }
        }
        KeyCode::Char('b') => {
            if !app.windows.is_empty() {
                app.mode = InteractionMode::Scrollback;
            }
        }
        KeyCode::Char('/') => {
            if !app.windows.is_empty() {
                app.mode = InteractionMode::Search;
            }
        }

        // Toggle visibility
        KeyCode::Char('h') => {
            if let Some(window) = app.focused_window_mut() {
                window.visible = !window.visible;
            }
        }

        _ => {}
    }

    Ok(())
}

/// Handle keys in add window mode (stub for now)
fn handle_add_window_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => {
            app.mode = InteractionMode::Normal;
        }
        // TODO: Implement file path input
        _ => {}
    }
    Ok(())
}

/// Handle keys in delete window mode (stub for now)
fn handle_delete_window_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('n') => {
            app.mode = InteractionMode::Normal;
        }
        // TODO: Implement window deletion
        _ => {}
    }
    Ok(())
}

/// Handle keys in swap window mode (stub for now)
fn handle_swap_window_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => {
            app.mode = InteractionMode::Normal;
        }
        // TODO: Implement window swapping
        _ => {}
    }
    Ok(())
}

/// Handle keys in scrollback mode (stub for now)
fn handle_scrollback_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.mode = InteractionMode::Normal;
        }
        // TODO: Implement scrollback navigation
        _ => {}
    }
    Ok(())
}

/// Handle keys in search mode (stub for now)
fn handle_search_mode(app: &mut App, key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => {
            app.mode = InteractionMode::Normal;
        }
        // TODO: Implement search input
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtail_config::Config;
    use rtail_buffer::CircularBuffer;
    use rtail_core::SourceId;
    use std::sync::{Arc, RwLock};
    use crate::Window;

    fn create_test_window(label: &str) -> Window {
        let buffer = Arc::new(RwLock::new(CircularBuffer::new()));
        Window::new(SourceId::new(), label.to_string(), buffer)
    }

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
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;

        let key = KeyEvent::new(KeyCode::Down, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.focus, 1);
    }

    #[test]
    fn test_up_arrow_changes_focus() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 1;

        let key = KeyEvent::new(KeyCode::Up, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.focus, 0);
    }

    #[test]
    fn test_j_key_moves_down() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;

        let key = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.focus, 1);
    }

    #[test]
    fn test_k_key_moves_up() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 1;

        let key = KeyEvent::new(KeyCode::Char('k'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.focus, 0);
    }

    #[test]
    fn test_focus_does_not_go_below_zero() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;

        let key = KeyEvent::new(KeyCode::Up, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.focus, 0);
    }

    #[test]
    fn test_focus_does_not_exceed_window_count() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 1;

        let key = KeyEvent::new(KeyCode::Down, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.focus, 1);
    }

    #[test]
    fn test_lowercase_p_toggles_focused_window_pause() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        app.focus = 0;

        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);

        let key = KeyEvent::new(KeyCode::Char('p'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert!(app.windows[0].paused);
        assert!(!app.windows[1].paused);

        handle_key(&mut app, key).unwrap();
        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);
    }

    #[test]
    fn test_uppercase_p_toggles_all_windows_pause() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));

        assert!(!app.all_paused);
        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);

        let key = KeyEvent::new(KeyCode::Char('P'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert!(app.all_paused);
        assert!(app.windows[0].paused);
        assert!(app.windows[1].paused);

        handle_key(&mut app, key).unwrap();
        assert!(!app.all_paused);
        assert!(!app.windows[0].paused);
        assert!(!app.windows[1].paused);
    }

    #[test]
    fn test_a_key_enters_add_window_mode() {
        let mut app = App::new(Config::default());
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::AddWindow);
    }

    #[test]
    fn test_d_key_enters_delete_window_mode() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('d'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::DeleteWindow);
    }

    #[test]
    fn test_d_key_ignored_with_no_windows() {
        let mut app = App::new(Config::default());
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('d'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_s_key_enters_swap_window_mode() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.add_window(create_test_window("Window 2"));
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::SwapWindow);
    }

    #[test]
    fn test_s_key_ignored_with_less_than_two_windows() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_b_key_enters_scrollback_mode() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Scrollback);
    }

    #[test]
    fn test_b_key_ignored_with_no_windows() {
        let mut app = App::new(Config::default());
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('b'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_slash_key_enters_search_mode() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('/'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Search);
    }

    #[test]
    fn test_slash_key_ignored_with_no_windows() {
        let mut app = App::new(Config::default());
        assert_eq!(app.mode, InteractionMode::Normal);

        let key = KeyEvent::new(KeyCode::Char('/'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_h_key_toggles_window_visibility() {
        let mut app = App::new(Config::default());
        app.add_window(create_test_window("Window 1"));
        app.focus = 0;

        assert!(app.windows[0].visible);

        let key = KeyEvent::new(KeyCode::Char('h'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert!(!app.windows[0].visible);

        handle_key(&mut app, key).unwrap();
        assert!(app.windows[0].visible);
    }

    #[test]
    fn test_esc_exits_add_window_mode() {
        let mut app = App::new(Config::default());
        app.mode = InteractionMode::AddWindow;

        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_esc_exits_delete_window_mode() {
        let mut app = App::new(Config::default());
        app.mode = InteractionMode::DeleteWindow;

        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_esc_exits_swap_window_mode() {
        let mut app = App::new(Config::default());
        app.mode = InteractionMode::SwapWindow;

        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_esc_exits_scrollback_mode() {
        let mut app = App::new(Config::default());
        app.mode = InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_esc_exits_search_mode() {
        let mut app = App::new(Config::default());
        app.mode = InteractionMode::Search;

        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }

    #[test]
    fn test_q_exits_scrollback_mode() {
        let mut app = App::new(Config::default());
        app.mode = InteractionMode::Scrollback;

        let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::empty());
        handle_key(&mut app, key).unwrap();

        assert_eq!(app.mode, InteractionMode::Normal);
    }
}
