//! Dioxus UI library.
//!
//! This crate contains the desktop application UI using Dioxus 0.7.

pub mod app;
pub mod components;

pub use app::{App, Route, HomeContent, AboutContent, SettingsContent};
pub use components::chat::ChatContent;
pub use components::terminal::Terminal;
