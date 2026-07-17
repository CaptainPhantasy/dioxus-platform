//! Sidecar Pattern Inference Engine for Gemma 3
//!
//! This module communicates with llama-server running on localhost:8081
//! instead of loading the model directly into Rust process memory.
//!
//! Benefits:
//! - Decouples "Brain" (llama-server) from "Face" (Rust API)
//! - Avoids Rust FFI binding issues with Gemma 3 architecture
//! - Allows independent scaling of inference vs API layer
//! - Reduces Rust process memory footprint

use anyhow::Result;
use reqwest::Client;
use serde_json::json;
use tokio::sync::mpsc;
use tracing::{debug, error, info};

const LLAMA_SERVER_URL: &str = "http://localhost:8081";

fn drain_complete_lines(buffer: &mut Vec<u8>) -> Vec<String> {
    let mut lines = Vec::new();
    while let Some(newline) = buffer.iter().position(|byte| *byte == b'\n') {
        let bytes: Vec<u8> = buffer.drain(..=newline).collect();
        lines.push(String::from_utf8_lossy(&bytes).trim().to_string());
    }
    lines
}

fn parse_sse_event(line: &str) -> Option<(Option<String>, Option<u32>, bool)> {
    let json_str = line.strip_prefix("data: ")?;
    let json_val = serde_json::from_str::<serde_json::Value>(json_str).ok()?;
    let content = json_val
        .get("content")
        .and_then(|value| value.as_str())
        .filter(|content| !content.is_empty())
        .map(str::to_owned);
    let token_id = json_val
        .get("token")
        .and_then(|token| token.as_u64())
        .and_then(|token| u32::try_from(token).ok());
    let finished = json_val
        .get("stop")
        .and_then(|stop| stop.as_bool())
        .unwrap_or(false);

    Some((content, token_id, finished))
}

pub struct ModelManager {
    client: Client,
    server_url: String,
}

/// Token event for SSE streaming
#[derive(Debug, Clone, serde::Serialize)]
pub struct TokenEvent {
    pub token: String,
    pub token_id: Option<u32>,
    pub finished: bool,
}

impl ModelManager {
    pub fn new(_model_path: Option<String>) -> Result<Self> {
        info!("🔗 HTTP Inference Engine initialized");
        info!("   Server: {}", LLAMA_SERVER_URL);
        info!("   Mode: llama-server HTTP API");

        Ok(Self {
            client: Client::new(),
            server_url: LLAMA_SERVER_URL.to_string(),
        })
    }

    /// Format prompt with Gemma 3 chat template
    fn format_prompt(&self, prompt: &str) -> String {
        format!(
            "<start_of_turn>user\n{}<end_of_turn>\n<start_of_turn>model\n",
            prompt
        )
    }

    /// Generate with streaming support (returns channel receiver)
    pub async fn generate_stream(
        &self,
        req: InferenceRequest,
    ) -> Result<mpsc::Receiver<TokenEvent>, String> {
        let (tx, rx) = mpsc::channel(100);

        let formatted_prompt = self.format_prompt(&req.prompt);
        let server_url = self.server_url.clone();
        let client = self.client.clone();

        debug!("Sending streaming request to llama-server...");
        debug!("Prompt length: {} chars", formatted_prompt.len());

        tokio::spawn(async move {
            if let Err(e) =
                Self::stream_llama_server(client, server_url, formatted_prompt, tx).await
            {
                error!("Inference failed: {}", e);
            }
        });

        Ok(rx)
    }

    /// Stream from llama-server via HTTP
    async fn stream_llama_server(
        client: Client,
        server_url: String,
        prompt: String,
        tx: mpsc::Sender<TokenEvent>,
    ) -> Result<()> {
        let request_body = json!({
            "prompt": prompt,
            "n_predict": 512,
            "stream": true,
            "temperature": 0.7,
            "top_p": 0.9,
            "top_k": 40,
        });

        let response = client
            .post(format!("{}/completion", server_url))
            .json(&request_body)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("HTTP request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!(
                "Server returned status: {}",
                response.status()
            ));
        }

        // Stream the response
        let mut stream = response.bytes_stream();
        let mut buffer = Vec::new();

        use futures::StreamExt;
        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result.map_err(|e| anyhow::anyhow!("Stream error: {}", e))?;

            // Keep incomplete SSE lines buffered across arbitrary network chunks.
            buffer.extend_from_slice(&chunk);
            for line in drain_complete_lines(&mut buffer) {
                let Some((content, token_id, finished)) = parse_sse_event(&line) else {
                    continue;
                };

                if let Some(token) = content {
                    let _ = tx
                        .send(TokenEvent {
                            token,
                            token_id,
                            finished: false,
                        })
                        .await;
                }

                if finished {
                    let _ = tx
                        .send(TokenEvent {
                            token: String::new(),
                            token_id: None,
                            finished: true,
                        })
                        .await;
                    return Ok(());
                }
            }
        }

        // Send final completion event
        let _ = tx
            .send(TokenEvent {
                token: String::new(),
                token_id: None,
                finished: true,
            })
            .await;

        Ok(())
    }

    /// Simple non-streaming generation
    pub async fn generate(&self, req: InferenceRequest) -> Result<String, String> {
        let formatted_prompt = self.format_prompt(&req.prompt);

        let request_body = json!({
            "prompt": formatted_prompt,
            "n_predict": 512,
            "stream": false,
            "temperature": 0.7,
            "top_p": 0.9,
            "top_k": 40,
        });

        let response = self
            .client
            .post(format!("{}/completion", self.server_url))
            .json(&request_body)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Server returned status: {}", response.status()));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let content = json
            .get("content")
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string();

        Ok(content)
    }
}

/// Inference request parameters
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InferenceRequest {
    pub prompt: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(dead_code)]
pub struct InferenceResponse {
    pub text: String,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}

#[cfg(test)]
mod tests {
    use super::{drain_complete_lines, parse_sse_event};

    #[test]
    fn retains_partial_sse_lines_between_chunks() {
        let mut buffer = b"data: {\"content\":\"hel".to_vec();
        assert!(drain_complete_lines(&mut buffer).is_empty());

        buffer.extend_from_slice(b"lo\",\"token\":7}\n");
        let lines = drain_complete_lines(&mut buffer);

        assert_eq!(lines, vec![r#"data: {"content":"hello","token":7}"#]);
        assert!(buffer.is_empty());
    }

    #[test]
    fn parses_content_and_completion_events() {
        assert_eq!(
            parse_sse_event(r#"data: {"content":"hello","token":7}"#),
            Some((Some("hello".to_string()), Some(7), false))
        );
        assert_eq!(
            parse_sse_event(r#"data: {"content":"","stop":true}"#),
            Some((None, None, true))
        );
    }
}
