//! Shared business logic crate.
//!
//! This crate contains pure Rust logic with no UI dependencies.
//! It can be used by both CLI and UI crates.

pub mod models;
pub mod state;

pub use models::*;
pub use state::*;

/// Shared application state that can be used across CLI and UI
#[derive(Debug, Clone)]
pub struct AppState {
    pub data: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            data: String::from("Hello from Shared!"),
        }
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_data(&mut self, new_data: String) {
        self.data = new_data;
    }

    pub fn get_data(&self) -> &str {
        &self.data
    }
}
