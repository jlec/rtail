//! # rtail-tui
//!
//! Terminal UI components using ratatui.

#![warn(clippy::all)]

pub mod app;
pub mod event_loop;
pub mod layout;
pub mod input;
pub mod render;
pub mod scrollback;
pub mod window;
pub mod window_manager;

pub use app::App;
pub use event_loop::{EventLoop, EventLoopConfig};
pub use layout::{Layout, WindowPosition};
pub use scrollback::ScrollbackState;
pub use window::Window;
pub use window_manager::WindowManagementState;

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
