//! State management utilities.

use std::sync::{Arc, Mutex};
use std::collections::HashMap;

/// Thread-safe state container
pub type SharedState<T> = Arc<Mutex<T>>;

/// Create a new shared state instance
pub fn create_shared_state<T>(initial: T) -> SharedState<T> {
    Arc::new(Mutex::new(initial))
}

/// Simple key-value store for application state
#[derive(Debug, Default)]
pub struct KeyValueStore {
    data: HashMap<String, String>,
}

impl KeyValueStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.data.remove(key)
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.data.keys()
    }
}
