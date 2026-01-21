//! CLI Application Entry Point
//!
//! This is the main entry point for the CLI application.
//! It uses the `shared` crate for business logic and can launch the `ui` desktop app.

use clap::{Parser, Subcommand};
use shared::{AppState, KeyValueStore};

#[derive(Parser)]
#[command(name = "dioxus-cli")]
#[command(about = "Dioxus CLI Application", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the desktop UI
    Ui,
    /// Run a command using shared business logic
    Run {
        /// The data to process
        data: String,
    },
    /// Show application state
    State,
    /// Store a key-value pair
    Set {
        /// The key to store
        key: String,
        /// The value to associate with the key
        value: String,
    },
    /// Retrieve a value by key
    Get {
        /// The key to retrieve
        key: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Ui => launch_ui(),
        Commands::Run { data } => run_command(data),
        Commands::State => show_state(),
        Commands::Set { key, value } => set_value(key, value),
        Commands::Get { key } => get_value(key),
    }
}

/// Launch the Dioxus desktop UI
fn launch_ui() {
    println!("Launching Dioxus desktop application...");
    println!("Note: The UI application is managed by the 'ui' crate.");
    println!("To run the UI directly, use: cargo run --bin ui --manifest-path ui/Cargo.toml");
    println!();
    println!("Alternatively, you can run:");
    println!("  cargo run -p ui");
}

/// Run a command using shared business logic
fn run_command(data: String) {
    println!("Processing data: {}", data);

    let mut state = AppState::new();
    state.update_data(data.clone());

    println!("Shared state updated with: {}", state.get_data());
    println!("Command executed successfully.");
}

/// Show current application state
fn show_state() {
    let state = AppState::new();
    println!("Current application state:");
    println!("  Data: {}", state.get_data());
    println!("  Status: Ready");
}

/// Store a key-value pair
fn set_value(key: String, value: String) {
    let mut store = KeyValueStore::new();
    store.set(key.clone(), value.clone());
    println!("Stored: {} = {}", key, value);
}

/// Retrieve a value by key
fn get_value(key: String) {
    let store = KeyValueStore::new();
    match store.get(&key) {
        Some(value) => println!("Retrieved: {} = {}", key, value),
        None => println!("Key '{}' not found in store", key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::new();
        assert_eq!(state.get_data(), "Hello from Shared!");
    }

    #[test]
    fn test_app_state_update() {
        let mut state = AppState::new();
        state.update_data("Test data".to_string());
        assert_eq!(state.get_data(), "Test data");
    }

    #[test]
    fn test_key_value_store() {
        let mut store = KeyValueStore::new();
        store.set("test_key".to_string(), "test_value".to_string());
        assert_eq!(store.get("test_key"), Some(&"test_value".to_string()));
    }
}
