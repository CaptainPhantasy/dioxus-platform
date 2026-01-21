//! Data models for the application.

use serde::{Deserialize, Serialize};

/// Primary data model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataItem {
    pub id: String,
    pub name: String,
    pub value: String,
}

impl DataItem {
    pub fn new(id: String, name: String, value: String) -> Self {
        Self { id, name, value }
    }
}
