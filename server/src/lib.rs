pub mod inference;

use anyhow::Result;
use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::{sse::{Event, Sse}, IntoResponse},
    routing::{get, post},
    Router,
};
use futures::Stream;
use serde_json::json;
use sqlx::SqlitePool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use std::convert::Infallible;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, error, warn};

use inference::{ModelManager, InferenceRequest};

/// Application state
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub model: Arc<ModelManager>,
}

/// Build the Axum router
pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/health", get(health_check))
        .route("/inference/stream", post(inference_stream))
        .route("/inference/generate", post(inference_generate))
        .layer(cors)
        .with_state(state)
}

/// Health check endpoint
async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({
        "status": "healthy",
        "backend": "axum",
        "accelerator": "metal (Apple Silicon M4)"
    })))
}

/// Streaming inference endpoint (SSE)
async fn inference_stream(
    State(state): State<AppState>,
    Json(req): Json<InferenceRequest>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    info!("Received streaming inference request: {} chars", req.prompt.len());

    use async_stream::stream;
    
    // Get streaming receiver from model
    let mut rx = match state.model.generate_stream(req).await {
        Ok(rx) => rx,
        Err(e) => {
            error!("Inference failed: {}", e);
            let error_msg = e.to_string();
            let error_stream: Pin<Box<dyn Stream<Item = Result<Event, Infallible>> + Send>> =
                Box::pin(futures::stream::once(async move {
                    Ok::<_, Infallible>(Event::default().json_data(json!({
                        "error": error_msg,
                        "finished": true
                    })).unwrap())
                }));
            return Sse::new(error_stream).keep_alive(
                axum::response::sse::KeepAlive::new()
                    .interval(std::time::Duration::from_secs(1))
                    .text("keepalive"),
            );
        }
    };

    // Stream tokens as they arrive
    let sse_stream: Pin<Box<dyn Stream<Item = Result<Event, Infallible>> + Send>> = 
        Box::pin(stream! {
            yield Ok(Event::default().data("[START]"));
            
            while let Some(event) = rx.recv().await {
                let json_data = json!({
                    "token": event.token,
                    "token_id": event.token_id,
                    "finished": event.finished,
                });
                
                yield Ok(Event::default().json_data(json_data).unwrap());
                
                if event.finished {
                    break;
                }
            }
            
            yield Ok(Event::default().json_data(json!({
                "token": "",
                "finished": true,
            })).unwrap());
        });

    Sse::new(sse_stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(std::time::Duration::from_secs(1))
            .text("keepalive"),
    )
}

/// Non-streaming inference endpoint
async fn inference_generate(
    State(state): State<AppState>,
    Json(req): Json<InferenceRequest>,
) -> impl IntoResponse {
    info!("Received inference request (non-streaming): {} chars", req.prompt.len());

    // Use the ModelManager's async generate method
    match state.model.generate(req).await {
        Ok(response) => (StatusCode::OK, Json(json!({
            "response": response
        }))).into_response(),
        
        Err(e) => {
            error!("Inference failed: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
                "error": e.to_string()
            }))).into_response()
        }
    }
}

/// User model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

/// API Key model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub key_hash: String,
    pub created_at: DateTime<Utc>,
}

/// Usage record model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub id: Uuid,
    pub api_key_id: Uuid,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub model: String,
    pub endpoint: String,
    pub created_at: DateTime<Utc>,
}

/// Initialize the database with schema
pub async fn init_db() -> Result<SqlitePool> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:legacy_ai.db".to_string());

    info!("🗄️  Initializing database: {}", database_url);

    // Try to connect to existing database, or create new one
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .map_err(|e| {
            warn!("Failed to connect to database: {}, creating new one", e);
            e
        });

    let pool = match pool {
        Ok(p) => p,
        Err(_) => {
            // Create new database file
            info!("Creating new database file: {}", database_url);
            sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(10)
                .connect(&format!("{}?mode=rwc", database_url))
                .await?
        }
    };

    info!("✅ Database connected successfully");

    // Run migrations to create schema
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            email TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS api_keys (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL REFERENCES users(id),
            key_hash TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS usage_records (
            id TEXT PRIMARY KEY,
            api_key_id TEXT NOT NULL REFERENCES api_keys(id),
            prompt_tokens INTEGER NOT NULL,
            completion_tokens INTEGER NOT NULL,
            model TEXT NOT NULL,
            endpoint TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_api_keys_key_hash ON api_keys(key_hash);
        CREATE INDEX IF NOT EXISTS idx_usage_api_key ON usage_records(api_key_id);
        CREATE INDEX IF NOT EXISTS idx_usage_created_at ON usage_records(created_at);
    "#)
    .execute(&pool)
    .await?;

    info!("✅ Database schema created/verified");

    Ok(pool)
}

/// Main server entry point
pub async fn run_server(port: u16, model_path: PathBuf) -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into())
        )
        .init();

    info!("🚀 Starting Legacy AI Server");
    info!("📍 Model path: {:?}", model_path);
    info!("🌐 Port: {}", port);

    // Initialize components
    let db = init_db().await?;
    
    // Initialize CLI wrapper inference engine
    let model_path_opt = std::env::var("MODEL_PATH").ok();
    
    let model = Arc::new(ModelManager::new(model_path_opt)?);

    let state = AppState { db, model };

    // Create router
    let app = create_router(state);

    // Start server
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("✅ Server listening on http://0.0.0.0:{}", port);

    axum::serve(listener, app)
        .await
        .map_err(|e| anyhow::anyhow!("Server error: {}", e))
}
