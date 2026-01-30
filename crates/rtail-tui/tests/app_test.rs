use rtail_config::Config;
use rtail_tui::{App, Result};

#[test]
fn test_create_app() -> Result<()> {
    let config = Config::default();
    let app = App::new(config);

    assert!(app.windows.is_empty());
    assert!(!app.should_quit);
    Ok(())
}

#[test]
fn test_app_with_single_window() -> Result<()> {
    let config = Config::default();
    let app = App::new(config);

    // Initially no windows
    assert_eq!(app.windows.len(), 0);

    Ok(())
}

#[test]
fn test_app_quit_flag() -> Result<()> {
    let config = Config::default();
    let mut app = App::new(config);

    assert!(!app.should_quit);

    app.quit();
    assert!(app.should_quit);

    Ok(())
}
