//! # rtail-tui
//!
//! Terminal UI components using ratatui.

#![warn(clippy::all)]

pub mod app;
pub mod layout;
pub mod input;
pub mod render;
pub mod scrollback;
pub mod window;

pub use app::App;
pub use layout::{Layout, WindowPosition};
pub use scrollback::ScrollbackState;
pub use window::Window;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TuiError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Render error: {0}")]
    Render(String),

    #[error("Input error: {0}")]
    Input(String),
}

pub type Result<T> = std::result::Result<T, TuiError>;
