mod inference;

pub use inference::{InferenceRequest, TokenEvent, ModelManager};

use anyhow::Result;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    // Default model path - should be replaced with actual model location
    let model_path = std::env::var("MODEL_PATH")
        .unwrap_or_else(|_| "./models/placeholder".to_string())
        .into();

    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    // Call the run_server function from lib.rs
    server::run_server(port, model_path).await
}
